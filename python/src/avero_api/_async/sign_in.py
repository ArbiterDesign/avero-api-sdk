from __future__ import annotations

import asyncio
import time
from collections.abc import Awaitable, Callable, Mapping, Sequence
from typing import Any

from .. import _utils
from .._errors import AveroError
from .._models import PendingSignIn, Scope, Tokens
from .http import AsyncApiClient, AsyncHttpClient
from .resources import AsyncPlayerResource

REFRESH_CACHE_SECONDS = 60


class _Refresh:
    def __init__(self) -> None:
        self.lock = asyncio.Lock()
        self.tokens: Tokens | None = None
        self.finished_at = 0.0


class AsyncSignIn:
    """Sign in with Avero (OAuth 2.0 with PKCE).

    Args:
        redirect_url: Must match one of your app's redirect URLs exactly.
        scopes: Scopes to request.
        client_id: Defaults to the ``AVERO_CLIENT_ID`` environment variable.
        client_secret: Defaults to the ``AVERO_CLIENT_SECRET`` environment variable.
        timeout: Request timeout in seconds.
        retries: Number of retries for rate limits, server errors and network errors.
        base_url: API base URL.
        authorize_url: Authorization page URL.
    """

    def __init__(
        self,
        redirect_url: str,
        scopes: Sequence[Scope] = ("identity",),
        *,
        client_id: str | None = None,
        client_secret: str | None = None,
        timeout: float = 10,
        retries: int = 3,
        base_url: str = _utils.BASE_URL,
        authorize_url: str = _utils.AUTHORIZE_URL,
    ) -> None:
        id = _utils.env(client_id, "AVERO_CLIENT_ID")
        secret = _utils.env(client_secret, "AVERO_CLIENT_SECRET")
        if not id or not secret:
            raise ValueError(
                "Missing client ID or secret. Set AVERO_CLIENT_ID and AVERO_CLIENT_SECRET"
            )
        self._http = AsyncHttpClient(base_url, timeout, retries)
        self._client_id = id
        self._client_secret = secret
        self._redirect_url = redirect_url
        self._scope = " ".join(scopes)
        self._authorize_url = authorize_url
        self._refreshes: dict[str, _Refresh] = {}

    def start(self) -> tuple[str, PendingSignIn]:
        """Create an authorization URL.

        Store the second value in the user's session for ``finish()``.
        """
        return _utils.create_authorize_url(
            self._authorize_url, self._client_id, self._redirect_url, self._scope
        )

    async def finish(
        self,
        params: str | Mapping[str, Any],
        pending: PendingSignIn | Mapping[str, str] | None,
    ) -> Tokens:
        """Exchange the callback's code for tokens.

        Args:
            params: The callback URL or its query parameters.
            pending: The value from ``start()``.

        Raises:
            AveroError: ``access_denied`` if the player cancelled, ``state_mismatch`` if the state
                is wrong.
        """
        code, verifier = _utils.parse_callback(params, pending)
        return await self._request_tokens(
            grant_type="authorization_code",
            code=code,
            redirect_uri=self._redirect_url,
            code_verifier=verifier,
        )

    def player(
        self, tokens: Tokens, save: Callable[[Tokens], Awaitable[None]] | None = None
    ) -> AsyncSignedInPlayer:
        """Create a client for a signed-in player.

        The access token is refreshed when it expires.

        Args:
            tokens: The player's tokens.
            save: Called with the new tokens after each refresh.
        """
        return AsyncSignedInPlayer(self, self._http, tokens, save)

    async def refresh(self, refresh_token: str) -> Tokens:
        """Get a new pair of tokens. ``player()`` does this automatically."""
        cutoff = time.monotonic() - REFRESH_CACHE_SECONDS
        for token, entry in list(self._refreshes.items()):
            if entry.tokens and entry.finished_at < cutoff:
                self._refreshes.pop(token, None)

        # Using a refresh token twice revokes the player's tokens, so concurrent calls share one
        refresh = self._refreshes.setdefault(refresh_token, _Refresh())
        async with refresh.lock:
            if refresh.tokens is None:
                try:
                    refresh.tokens = await self._request_tokens(
                        grant_type="refresh_token", refresh_token=refresh_token
                    )
                except AveroError:
                    self._refreshes.pop(refresh_token, None)
                    raise
                refresh.finished_at = time.monotonic()
            return refresh.tokens

    async def revoke(self, token: str) -> None:
        """Revoke all of your app's tokens for a player, given either of their tokens."""
        await self._post("/v1/oauth/revoke", token=token)

    async def aclose(self) -> None:
        await self._http.aclose()

    async def __aenter__(self) -> AsyncSignIn:
        return self

    async def __aexit__(self, *args: object) -> None:
        await self.aclose()

    async def _request_tokens(self, **params: str) -> Tokens:
        return _utils.parse_tokens(await self._post("/v1/oauth/token", **params))

    async def _post(self, path: str, **params: str) -> dict[str, Any]:
        credentials = {"client_id": self._client_id, "client_secret": self._client_secret}
        res = await self._http.request("POST", path, data={**params, **credentials})
        return res.json()


class AsyncSignedInPlayer(AsyncPlayerResource):
    def __init__(
        self,
        sign_in: AsyncSignIn,
        http: AsyncHttpClient,
        tokens: Tokens,
        save: Callable[[Tokens], Awaitable[None]] | None,
    ) -> None:
        super().__init__(AsyncApiClient(http, self._access_token), tokens["player_id"])
        self.tokens = tokens
        self._sign_in = sign_in
        self._save = save

    async def sign_out(self) -> None:
        """Revoke the player's tokens."""
        await self._sign_in.revoke(self.tokens["refresh_token"])

    async def _access_token(self) -> str:
        current = self.tokens
        if current["expires_at"] - 60 > time.time():
            return current["access_token"]

        try:
            tokens = await self._sign_in.refresh(current["refresh_token"])
        except AveroError as exc:
            if exc.code != "invalid_grant":
                raise
            message = "The player needs to sign in again."
            raise AveroError(401, "token_invalid", message) from exc
        if self.tokens is current:
            self.tokens = tokens
            if self._save:
                await self._save(tokens)
        return tokens["access_token"]
