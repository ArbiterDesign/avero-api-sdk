import json
import time
from urllib.parse import parse_qsl, urlencode, urlsplit

import pytest
from server import EXAMPLES, PLAYER_ID, error

from avero_api import AveroError


@pytest.fixture
def get_tokens(runner, server):
    def get(sign_in):
        url, pending = sign_in.start()
        return runner.run(sign_in.finish(server.approve(url), pending))

    return get


def test_start(create_sign_in):
    url, pending = create_sign_in().start()
    params = dict(parse_qsl(urlsplit(url).query))
    assert url.startswith("https://developers.avero.gg/authorize?")
    assert len(params.pop("code_challenge")) == 43
    assert params == {
        "client_id": "app",
        "redirect_uri": "http://localhost:3000/callback",
        "response_type": "code",
        "scope": "identity inventory",
        "state": pending["state"],
        "code_challenge_method": "S256",
    }


def test_requires_credentials(create_sign_in, monkeypatch):
    monkeypatch.delenv("AVERO_CLIENT_SECRET", raising=False)
    with pytest.raises(ValueError, match="Missing client ID or secret"):
        create_sign_in(client_secret=None)


@pytest.mark.parametrize(
    "convert",
    [dict, lambda query: f"/callback?{urlencode(query)}"],
    ids=["query", "url"],
)
def test_finish(runner, server, create_sign_in, convert):
    sign_in = create_sign_in()
    url, pending = sign_in.start()
    pending = json.loads(json.dumps(pending))
    tokens = runner.run(sign_in.finish(convert(server.approve(url)), pending))
    assert tokens["player_id"] == PLAYER_ID
    assert tokens["scopes"] == ["identity", "inventory"]
    assert tokens["expires_at"] == pytest.approx(time.time() + 3600, abs=5)
    assert server.requests[0]["form"]["redirect_uri"] == "http://localhost:3000/callback"


def test_finish_checks_state(runner, server, create_sign_in):
    sign_in = create_sign_in()
    url, pending = sign_in.start()
    query = server.approve(url)
    for params, stored in [
        ({**query, "state": "x"}, pending),
        ({"code": "x"}, pending),
        ({"code": "x"}, {}),
        (query, None),
    ]:
        with pytest.raises(AveroError) as exc:
            runner.run(sign_in.finish(params, stored))
        assert exc.value.code == "state_mismatch"
    assert server.requests == []


def test_finish_when_cancelled(runner, create_sign_in):
    sign_in = create_sign_in()
    _, pending = sign_in.start()
    with pytest.raises(AveroError) as exc:
        params = {"error": "access_denied", "state": pending["state"]}
        runner.run(sign_in.finish(params, pending))
    assert exc.value.code == "access_denied"


def test_player(runner, server, create_sign_in, get_tokens):
    sign_in = create_sign_in()
    player = sign_in.player(get_tokens(sign_in))
    assert player.id == PLAYER_ID
    for example in EXAMPLES:
        if "signedIn" in example:
            body = example["body"][example["list"]] if "list" in example else example["body"]
            assert runner.run(getattr(player, example["signedIn"])()) == body
    assert server.requests[-1]["token"] == player.tokens["access_token"]


def test_refreshes_expired_tokens_once(runner, server, create_sign_in, get_tokens):
    sign_in = create_sign_in()
    server.expires_in = 30
    expired = get_tokens(sign_in)
    server.expires_in = 3600

    saved = []
    player = sign_in.player(expired, runner.callback(saved.append))
    same_player = sign_in.player(expired)
    runner.gather(*[player.inventory] * 20, same_player.inventory)
    runner.run(sign_in.player(expired).inventory())

    refreshes = [r for r in server.requests if r["form"].get("grant_type") == "refresh_token"]
    assert len(refreshes) == 1
    assert saved and all(tokens == player.tokens for tokens in saved)
    assert player.tokens["refresh_token"] != expired["refresh_token"]


@pytest.mark.parametrize("expired", [False, True])
def test_signed_out_player(runner, create_sign_in, get_tokens, expired):
    sign_in = create_sign_in()
    tokens = get_tokens(sign_in)
    player = sign_in.player({**tokens, "expires_at": 0} if expired else tokens)
    runner.run(player.sign_out())
    with pytest.raises(AveroError) as exc:
        runner.run(player.inventory())
    assert (exc.value.status, exc.value.code) == (401, "token_invalid")


def test_retries_rate_limited_token_requests(runner, server, create_sign_in):
    sign_in = create_sign_in()
    url, pending = sign_in.start()
    server.queue = [(429, {"error": "Rate limit exceeded"}, {"Retry-After": "1"})]
    runner.run(sign_in.finish(server.approve(url), pending))
    assert len(server.requests) == 2


def test_does_not_retry_failed_token_requests(runner, server, create_sign_in):
    server.queue = [error(500, "server_error")]
    sign_in = create_sign_in()
    with pytest.raises(AveroError) as exc:
        runner.run(sign_in.refresh("avr_x"))
    assert exc.value.status == 500
    assert sign_in._refreshes == {}
    assert len(server.requests) == 1


def test_oauth_errors(runner, create_sign_in):
    with pytest.raises(AveroError) as exc:
        runner.run(create_sign_in(client_secret="wrong").refresh("avr_x"))
    assert (exc.value.status, exc.value.code) == (401, "invalid_client")
