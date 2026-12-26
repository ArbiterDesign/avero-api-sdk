from __future__ import annotations

import base64
import hashlib
import os
import secrets
import threading
import time
from collections.abc import Mapping
from typing import Any
from urllib.parse import parse_qsl, quote, urlencode, urlsplit

import httpx

from ._errors import AveroError
from ._models import PendingSignIn, RateLimits, Tokens

VERSION = "0.1.0"
BASE_URL = "https://api.avero.gg"
AUTHORIZE_URL = "https://developers.avero.gg/authorize"
MAX_RETRY_WAIT = 60
MAX_CACHE_ENTRIES = 1000


def env(value: str | None, name: str) -> str | None:
    return (value or os.environ.get(name, "")).strip() or None


def encode_id(id: str) -> str:
    if not isinstance(id, str) or not id.strip():
        raise ValueError("ID can't be empty")
    # A URL parser would treat these as "go up a level"
    if id.strip() in (".", ".."):
        raise ValueError("Invalid ID")
    return quote(id.strip(), safe="")


def check_base_url(url: str) -> str:
    parts = urlsplit(url)
    if parts.scheme != "https" and parts.hostname not in ("localhost", "127.0.0.1"):
        raise ValueError("base_url must use https")
    return url


def build_url(path: str, query: Mapping[str, Any]) -> str:
    params = urlencode({key: value for key, value in query.items() if value is not None})
    return f"{path}?{params}" if params else path


def parse_error(res: httpx.Response) -> AveroError | None:
    try:
        body = res.json()
    except ValueError:
        body = None
        if res.is_success:
            return AveroError(0, "network_error", "The response wasn't valid JSON.")
    if res.is_success:
        return None

    status = res.status_code
    if isinstance(body, dict):
        error = body.get("error")
        if isinstance(error, dict) and "code" in error:
            return AveroError(
                status, error["code"], error.get("message", ""), error.get("resetsAt")
            )
        if "error_description" in body:
            return AveroError(status, str(error), body["error_description"])
    if status == 429:
        return AveroError(status, "minute_limit", "Too many requests.")
    code = "server_error" if status >= 500 else "unexpected_response"
    return AveroError(status, code, f"The API returned status {status}.")


def connection_error(cause: httpx.TransportError, timeout: float) -> AveroError:
    if isinstance(cause, httpx.TimeoutException):
        return AveroError(0, "timeout", f"No response after {timeout:g} seconds.")
    return AveroError(0, "network_error", "Couldn't reach the API.")


def retry_delay(
    error: AveroError, method: str, attempt: int, retry_after: str | None
) -> float | None:
    # Codes and refresh tokens are single use, so a POST is only retried if it was rate limited
    failed = method == "GET" and (error.status == 0 or error.status >= 500)
    if error.code != "minute_limit" and not failed:
        return None
    delay = float(retry_after) if retry_after and retry_after.isdigit() else 2.0**attempt
    return delay if delay <= MAX_RETRY_WAIT else None


def parse_rate_limits(headers: httpx.Headers) -> RateLimits | None:
    if "RateLimit-Limit" not in headers:
        return None
    return RateLimits(
        per_minute=int(headers["RateLimit-Limit"]),
        remaining_this_minute=int(headers.get("RateLimit-Remaining", 0)),
        resets_in=int(headers.get("RateLimit-Reset", 0)),
        per_month=int(headers.get("X-Quota-Limit", 0)),
        remaining_this_month=int(headers.get("X-Quota-Remaining", 0)),
    )


class Cache:
    def __init__(self) -> None:
        self._lock = threading.Lock()
        self._entries: dict[str, tuple[float, bytes]] = {}

    def get(self, url: str) -> bytes | None:
        with self._lock:
            entry = self._entries.get(url)
        return entry[1] if entry and entry[0] > time.monotonic() else None

    def set(self, url: str, body: bytes, ttl: int) -> None:
        with self._lock:
            self._entries.pop(url, None)
            self._entries[url] = (time.monotonic() + ttl, body)
            if len(self._entries) > MAX_CACHE_ENTRIES:
                del self._entries[next(iter(self._entries))]


def create_authorize_url(
    authorize_url: str, client_id: str, redirect_url: str, scope: str
) -> tuple[str, PendingSignIn]:
    pending = PendingSignIn(state=secrets.token_urlsafe(32), verifier=secrets.token_urlsafe(32))
    digest = hashlib.sha256(pending["verifier"].encode()).digest()
    params = {
        "client_id": client_id,
        "redirect_uri": redirect_url,
        "response_type": "code",
        "scope": scope,
        "state": pending["state"],
        "code_challenge": base64.urlsafe_b64encode(digest).rstrip(b"=").decode(),
        "code_challenge_method": "S256",
    }
    return f"{authorize_url}?{urlencode(params)}", pending


def parse_callback(
    params: str | Mapping[str, Any], pending: PendingSignIn | Mapping[str, str] | None
) -> tuple[str, str]:
    if isinstance(params, str):
        params = dict(parse_qsl(urlsplit(params).query))
    if not pending or not pending.get("state") or params.get("state") != pending["state"]:
        raise AveroError(0, "state_mismatch", "The state doesn't match this session.")
    if params.get("error"):
        raise AveroError(0, params["error"], f"Sign-in failed: {params['error']}")
    return str(params.get("code", "")), pending["verifier"]


def parse_tokens(body: dict[str, Any]) -> Tokens:
    return Tokens(
        player_id=body["player_id"],
        access_token=body["access_token"],
        refresh_token=body["refresh_token"],
        expires_at=int(time.time()) + body["expires_in"],
        scopes=body["scope"].split(" "),
    )
