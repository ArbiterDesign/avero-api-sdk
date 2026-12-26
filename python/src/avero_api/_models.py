from __future__ import annotations

from dataclasses import dataclass
from typing import Generic, Literal, TypedDict, TypeVar

T = TypeVar("T")

Scope = Literal["identity", "inventory", "loadouts"]


class Tokens(TypedDict):
    player_id: str
    access_token: str
    refresh_token: str
    """Single use. Each refresh returns a new one."""
    expires_at: int
    """Unix timestamp in seconds."""
    scopes: list[Scope]


class PendingSignIn(TypedDict):
    state: str
    verifier: str


@dataclass(frozen=True)
class RateLimits:
    per_minute: int
    remaining_this_minute: int
    resets_in: int
    """Seconds until the minute limit resets."""
    per_month: int
    remaining_this_month: int


@dataclass(frozen=True)
class Page(Generic[T]):
    page: int
    total_pages: int
    items: list[T]
