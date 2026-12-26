from __future__ import annotations

import base64
import hashlib
import json
import threading
import time
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any
from urllib.parse import parse_qsl, urlsplit

EXAMPLES = json.loads((Path(__file__).parent / "examples.json").read_text())
PLAYER_ID = "66bc9f21d4a07be3905c1e42"
RATE_LIMIT_HEADERS = {
    "RateLimit-Limit": "60",
    "RateLimit-Remaining": "59",
    "RateLimit-Reset": "42",
    "X-Quota-Limit": "10000",
    "X-Quota-Remaining": "9990",
}
INVALID_GRANT = (400, {"error": "invalid_grant", "error_description": "Invalid code"}, {})


def error(status: int, code: str, headers: dict[str, str] | None = None, **extra: Any):
    return status, {"error": {"code": code, "message": code, **extra}}, headers or {}


class MockServer:
    def __init__(self) -> None:
        self.lock = threading.Lock()
        self.codes: dict[str, str] = {}
        self.access_tokens: set[str] = set()
        self.refresh_tokens: dict[str, bool] = {}
        self.reset()

        mock = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, *args: object) -> None:
                pass

            def do_GET(self) -> None:
                mock.handle(self)

            def do_POST(self) -> None:
                mock.handle(self)

        self.httpd = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.httpd.daemon_threads = True
        self.url = f"http://127.0.0.1:{self.httpd.server_port}"
        threading.Thread(target=self.httpd.serve_forever, daemon=True).start()

    def reset(self) -> None:
        self.requests: list[dict[str, Any]] = []
        self.queue: list[Any] = []
        self.expires_in = 3600

    def handle(self, request: BaseHTTPRequestHandler) -> None:
        length = int(request.headers.get("Content-Length") or 0)
        form = dict(parse_qsl(request.rfile.read(length).decode()))
        token = request.headers.get("Authorization", "").replace("Bearer ", "")
        with self.lock:
            self.requests.append(
                {"method": request.command, "url": request.path, "token": token, "form": form}
            )
            if self.queue:
                response = self.queue.pop(0)
            else:
                response = self.respond(urlsplit(request.path).path, token, form)

        if callable(response):
            response()
            return
        status, body, headers = response
        data = body.encode() if isinstance(body, str) else json.dumps(body).encode()
        request.send_response(status)
        request.send_header("Content-Length", str(len(data)))
        for name, value in headers.items():
            request.send_header(name, value)
        request.end_headers()
        request.wfile.write(data)

    def respond(self, path: str, token: str, form: dict[str, str]):
        if path.startswith("/v1/oauth/"):
            return self.oauth(path, form)
        if token != "avk_live_test" and token not in self.access_tokens:
            return error(401, "token_invalid" if token.startswith("avt_") else "key_invalid")
        for example in EXAMPLES:
            if example["path"] == path:
                return 200, example["body"], RATE_LIMIT_HEADERS
        return error(404, "not_found")

    def oauth(self, path: str, form: dict[str, str]):
        if form.get("client_id") != "app" or form.get("client_secret") != "secret":
            return 401, {"error": "invalid_client", "error_description": "Invalid client"}, {}
        if path == "/v1/oauth/revoke":
            self.revoke_all()
            return 200, {}, {}
        if form["grant_type"] == "authorization_code":
            digest = hashlib.sha256(form["code_verifier"].encode()).digest()
            challenge = base64.urlsafe_b64encode(digest).rstrip(b"=").decode()
            valid = self.codes.pop(form["code"], None) == challenge
            return self.issue_tokens() if valid else INVALID_GRANT
        used = self.refresh_tokens.get(form["refresh_token"])
        if used is None:
            return INVALID_GRANT
        if used:
            self.revoke_all()
            return INVALID_GRANT
        self.refresh_tokens[form["refresh_token"]] = True
        time.sleep(0.05)
        return self.issue_tokens()

    def issue_tokens(self):
        access_token, refresh_token = f"avt_{uuid.uuid4()}", f"avr_{uuid.uuid4()}"
        self.access_tokens.add(access_token)
        self.refresh_tokens[refresh_token] = False
        body = {
            "player_id": PLAYER_ID,
            "access_token": access_token,
            "token_type": "Bearer",
            "expires_in": self.expires_in,
            "refresh_token": refresh_token,
            "scope": "identity inventory",
        }
        return 200, body, {}

    def revoke_all(self) -> None:
        self.access_tokens.clear()
        self.refresh_tokens.clear()

    def approve(self, authorize_url: str) -> dict[str, str]:
        params = dict(parse_qsl(urlsplit(authorize_url).query))
        code = f"avc_{uuid.uuid4()}"
        self.codes[code] = params["code_challenge"]
        return {"code": code, "state": params["state"]}
