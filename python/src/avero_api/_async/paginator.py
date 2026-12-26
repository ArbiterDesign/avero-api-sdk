from __future__ import annotations

from collections.abc import AsyncIterator
from typing import TYPE_CHECKING, Any, Generic, TypeVar

from .._models import Page

if TYPE_CHECKING:
    from .http import AsyncApiClient

T = TypeVar("T")


class AsyncPaginator(Generic[T]):
    """A paginated list. Pages are fetched as you iterate."""

    def __init__(
        self, api: AsyncApiClient, path: str, key: str, query: dict[str, Any], ttl: int
    ) -> None:
        self._api = api
        self._path = path
        self._key = key
        self._query = query
        self._ttl = ttl

    async def page(self, page: int = 1) -> Page[T]:
        """Fetch a single page, starting at 1."""
        body = await self._api.get(self._path, {**self._query, "page": page}, self._ttl)
        return Page(body["page"], body["totalPages"], body[self._key])

    async def take(self, count: int) -> list[T]:
        """Fetch up to ``count`` items."""
        items: list[T] = []
        if count <= 0:
            return items
        async for item in self:
            items.append(item)
            if len(items) >= count:
                break
        return items

    async def __aiter__(self) -> AsyncIterator[T]:
        # New matches push older ones onto the next page, so skip repeats
        previous: set[Any] = set()
        page = 1
        while True:
            result = await self.page(page)
            ids: set[Any] = set()
            for item in result.items:
                id = item.get("id") if isinstance(item, dict) else None
                ids.add(id)
                if id is None or id not in previous:
                    yield item
            if page >= result.total_pages:
                return
            previous = ids
            page += 1
