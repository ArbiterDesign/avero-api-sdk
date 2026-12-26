from __future__ import annotations

from .. import _utils
from .._models import RateLimits
from ..types import App
from .http import AsyncApiClient, AsyncHttpClient
from .resources import AsyncGame, AsyncMatches, AsyncPlayers, AsyncStats


class AsyncAvero:
    """Avero API client.

    Args:
        key: API key. Defaults to the ``AVERO_KEY`` environment variable.
        cache: Cache responses in memory.
        timeout: Request timeout in seconds.
        retries: Number of retries for rate limits, server errors and network errors.
        base_url: API base URL.
    """

    def __init__(
        self,
        key: str | None = None,
        *,
        cache: bool = False,
        timeout: float = 10,
        retries: int = 3,
        base_url: str = _utils.BASE_URL,
    ) -> None:
        token = _utils.env(key, "AVERO_KEY")
        if not token:
            raise ValueError("Missing API key. Set AVERO_KEY or pass it to the client")

        async def get_token() -> str:
            return token

        self._api = AsyncApiClient(AsyncHttpClient(base_url, timeout, retries), get_token, cache)
        self.players = AsyncPlayers(self._api)
        self.matches = AsyncMatches(self._api)
        self.stats = AsyncStats(self._api)
        self.game = AsyncGame(self._api)

    async def app(self) -> App:
        """Get your app, plan and remaining requests."""
        return await self._api.get("/v1/app")

    @property
    def rate_limits(self) -> RateLimits | None:
        """Rate limits from the last response, or None before the first request."""
        return self._api.rate_limits

    async def aclose(self) -> None:
        await self._api.http.aclose()

    async def __aenter__(self) -> AsyncAvero:
        return self

    async def __aexit__(self, *args: object) -> None:
        await self.aclose()
