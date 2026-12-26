from __future__ import annotations

import asyncio
import json
from collections.abc import Awaitable, Callable
from typing import Any

import httpx

from .. import _utils
from .._errors import AveroError
from .._models import RateLimits
from .paginator import AsyncPaginator


class AsyncHttpClient:
    def __init__(self, base_url: str, timeout: float, retries: int) -> None:
        self.timeout = timeout
        self.retries = retries
        self._client = httpx.AsyncClient(
            base_url=_utils.check_base_url(base_url),
            timeout=timeout,
            headers={"User-Agent": f"avero-api-python/{_utils.VERSION}"},
        )

    async def request(
        self,
        method: str,
        url: str,
        *,
        token: str | None = None,
        data: dict[str, str] | None = None,
    ) -> httpx.Response:
        headers = {"Authorization": f"Bearer {token}"} if token else None
        attempt = 0
        while True:
            retry_after = None
            error: AveroError | None
            try:
                res = await self._client.request(method, url, headers=headers, data=data)
                error = _utils.parse_error(res)
                if error is None:
                    return res
                retry_after = res.headers.get("Retry-After")
            except httpx.TransportError as exc:
                error = _utils.connection_error(exc, self.timeout)
                error.__cause__ = exc

            delay = _utils.retry_delay(error, method, attempt, retry_after)
            if delay is None or attempt >= self.retries:
                raise error
            await asyncio.sleep(delay)
            attempt += 1

    async def aclose(self) -> None:
        await self._client.aclose()


class AsyncApiClient:
    def __init__(
        self, http: AsyncHttpClient, token: Callable[[], Awaitable[str]], cache: bool = False
    ) -> None:
        self.http = http
        self.token = token
        self.cache = _utils.Cache() if cache else None
        self.rate_limits: RateLimits | None = None

    async def get(self, path: str, query: dict[str, Any] | None = None, ttl: int = 0) -> Any:
        url = _utils.build_url(path, query or {})
        body = self.cache.get(url) if self.cache and ttl else None
        if body is None:
            res = await self.http.request("GET", url, token=await self.token())
            self.rate_limits = _utils.parse_rate_limits(res.headers) or self.rate_limits
            body = res.content
            if self.cache and ttl:
                self.cache.set(url, body, ttl)
        return json.loads(body)

    async def get_list(
        self, path: str, key: str, query: dict[str, Any] | None = None, ttl: int = 0
    ) -> Any:
        return (await self.get(path, query, ttl))[key]

    def paginate(
        self, path: str, key: str, query: dict[str, Any] | None = None, ttl: int = 0
    ) -> AsyncPaginator[Any]:
        return AsyncPaginator(self, path, key, query or {}, ttl)
