import asyncio
import pickle
import re
import time
from urllib.parse import urlencode

import pytest
from server import EXAMPLES, PLAYER_ID, error

from avero_api import AsyncAvero, Avero, AveroError, RateLimits
from avero_api._utils import MAX_CACHE_ENTRIES, Cache


def snake_case(name):
    return re.sub(r"[A-Z]", lambda match: f"_{match[0].lower()}", name)


@pytest.mark.parametrize(
    "example",
    [e for e in EXAMPLES if e["method"] and e["resource"] != "app"],
    ids=lambda e: f"{e['resource']}.{snake_case(e['method'])}",
)
def test_endpoint(runner, server, create_client, example):
    resource = getattr(create_client(), example["resource"])
    result = getattr(resource, snake_case(example["method"]))(*example["args"])
    if example.get("paginated"):
        assert runner.run(result.page()).items == example["body"][example["list"]]
        return

    body = example["body"][example["list"]] if "list" in example else example["body"]
    query = urlencode(example["query"])
    assert runner.run(result) == body
    assert server.requests == [
        {
            "method": "GET",
            "url": f"{example['path']}?{query}" if query else example["path"],
            "token": "avk_live_test",
            "form": {},
        }
    ]


def test_app(runner, create_client):
    example = next(e for e in EXAMPLES if e["path"] == "/v1/app")
    assert runner.run(create_client().app()) == example["body"]


def test_omits_unset_options(runner, server, create_client):
    runner.run(create_client().stats.weapons(days=7, mode="ffa"))
    assert server.requests[0]["url"] == "/v1/stats/weapons?days=7&mode=ffa"


def test_encodes_ids(runner, server, create_client):
    with pytest.raises(AveroError):
        runner.run(create_client().players.get("../app?x=1"))
    assert server.requests[0]["url"] == "/v1/u/..%2Fapp%3Fx%3D1"


def test_rejects_empty_ids(runner, create_client):
    with pytest.raises(ValueError, match="ID can't be empty"):
        runner.run(create_client().players.get(" "))


@pytest.mark.parametrize("id", [".", ".."])
def test_rejects_dot_segments(runner, create_client, id):
    with pytest.raises(ValueError, match="Invalid ID"):
        runner.run(create_client().players.get(id))


def test_requires_https(create_client):
    with pytest.raises(ValueError, match="must use https"):
        create_client(base_url="http://api.example.com")


def test_waits_for_retry_after(runner, server, create_client):
    server.queue = [error(429, "minute_limit", {"Retry-After": "1"})]
    start = time.monotonic()
    runner.run(create_client().app())
    assert time.monotonic() - start > 0.95
    assert len(server.requests) == 2


@pytest.mark.parametrize(
    "response",
    [error(500, "server_error"), (502, "<html>", {}), (200, '{"id":"lock', {})],
    ids=["server_error", "html", "truncated"],
)
def test_retries(runner, server, create_client, response):
    server.queue = [response]
    runner.run(create_client().app())
    assert len(server.requests) == 2


def test_raises_after_last_retry(runner, server, create_client):
    server.queue = [error(500, "server_error")] * 2
    with pytest.raises(AveroError) as exc:
        runner.run(create_client(retries=1).app())
    assert (exc.value.status, exc.value.code) == (500, "server_error")
    assert len(server.requests) == 2


def test_does_not_retry_other_errors(runner, server, create_client):
    with pytest.raises(AveroError, match="^not_found$") as exc:
        runner.run(create_client().players.get("unknown"))
    assert (exc.value.status, exc.value.code) == (404, "not_found")
    assert len(server.requests) == 1


def test_monthly_limit(runner, server, create_client):
    server.queue = [error(429, "month_limit", resetsAt="2027-01-01T00:00:00.000Z")]
    with pytest.raises(AveroError) as exc:
        runner.run(create_client().app())
    copy = pickle.loads(pickle.dumps(exc.value))
    assert (copy.code, copy.resets_at) == ("month_limit", "2027-01-01T00:00:00.000Z")
    assert len(server.requests) == 1


def test_does_not_wait_longer_than_a_minute(runner, server, create_client):
    server.queue = [error(429, "minute_limit", {"Retry-After": "3600"})]
    with pytest.raises(AveroError) as exc:
        runner.run(create_client().app())
    assert exc.value.code == "minute_limit"


def test_timeout(runner, server, create_client):
    server.queue = [lambda: time.sleep(0.5)]
    with pytest.raises(AveroError) as exc:
        runner.run(create_client(timeout=0.1, retries=0).app())
    assert (exc.value.status, exc.value.code) == (0, "timeout")


def test_connection_error(runner, create_client):
    with pytest.raises(AveroError) as exc:
        runner.run(create_client(base_url="http://127.0.0.1:1", retries=0).app())
    assert (exc.value.status, exc.value.code) == (0, "network_error")


def test_cache_is_off_by_default(runner, server, create_client):
    client = create_client()
    runner.run(client.game.maps())
    runner.run(client.game.maps())
    assert len(server.requests) == 2


def test_cache(runner, server, create_client):
    client = create_client(cache=True)
    runner.run(client.game.maps())[0]["name"] = "changed"
    assert runner.run(client.game.maps())[0]["name"] == "Crucible"
    assert len(server.requests) == 1

    runner.run(client.app())
    runner.run(client.app())
    assert len(server.requests) == 3


def test_does_not_cache_errors(runner, server, create_client):
    client = create_client(cache=True, retries=0)
    server.queue = [error(500, "server_error")]
    with pytest.raises(AveroError):
        runner.run(client.game.maps())
    assert len(runner.run(client.game.maps())) == 1


def test_cache_size():
    cache = Cache()
    for i in range(MAX_CACHE_ENTRIES + 1):
        cache.set(str(i), b"", 60)
    assert cache.get("0") is None
    assert cache.get("1") == b""


def matches(page, ids):
    return 200, {"page": page, "totalPages": 3, "matches": [{"id": id} for id in ids]}, {}


def test_pagination(runner, server, create_client):
    server.queue = [matches(1, "fe"), matches(2, "ed"), matches(3, "c")]
    result = runner.collect(create_client().players.matches(PLAYER_ID, mode="ffa"))
    assert [match["id"] for match in result] == ["f", "e", "d", "c"]
    assert [request["url"] for request in server.requests] == [
        f"/v1/u/{PLAYER_ID}/matches?mode=ffa&page={page}" for page in (1, 2, 3)
    ]


def test_take(runner, server, create_client):
    server.queue = [matches(1, "fe"), matches(2, "dc")]
    paginator = create_client().players.matches(PLAYER_ID)
    assert len(runner.run(paginator.take(3))) == 3
    assert runner.run(paginator.take(0)) == []
    assert len(server.requests) == 2


def test_key_from_environment(runner, server, monkeypatch):
    monkeypatch.setenv("AVERO_KEY", "avk_live_test\n")
    runner.run(runner.Avero(base_url=server.url).app())
    assert server.requests[0]["token"] == "avk_live_test"


def test_key_is_required(runner, monkeypatch):
    monkeypatch.delenv("AVERO_KEY", raising=False)
    with pytest.raises(ValueError, match="Missing API key"):
        runner.Avero()


def test_key_is_not_in_repr(create_client):
    client = create_client()
    assert "avk_live_test" not in repr(client) + repr(vars(client)) + repr(vars(client._api))


def test_rate_limits(runner, create_client):
    client = create_client()
    assert client.rate_limits is None
    runner.run(client.app())
    assert client.rate_limits == RateLimits(60, 59, 42, 10000, 9990)


def test_context_manager(server):
    with Avero("avk_live_test", base_url=server.url) as client:
        client.app()
    assert client._api.http._client.is_closed


def test_async_context_manager(server):
    async def main():
        async with AsyncAvero("avk_live_test", base_url=server.url) as client:
            await client.app()
        return client

    assert asyncio.run(main())._api.http._client.is_closed
