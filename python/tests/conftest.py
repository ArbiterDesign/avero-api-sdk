import asyncio
import inspect
from concurrent.futures import ThreadPoolExecutor

import pytest
from server import MockServer

import avero_api


class SyncRunner:
    Avero = avero_api.Avero
    SignIn = avero_api.SignIn

    def run(self, value):
        return value

    def collect(self, paginator):
        return list(paginator)

    def gather(self, *functions):
        with ThreadPoolExecutor(len(functions)) as executor:
            return [f.result() for f in [executor.submit(function) for function in functions]]

    def callback(self, function):
        return function


class AsyncRunner:
    Avero = avero_api.AsyncAvero
    SignIn = avero_api.AsyncSignIn

    def __init__(self):
        self.loop = asyncio.new_event_loop()

    def run(self, value):
        return self.loop.run_until_complete(value) if inspect.isawaitable(value) else value

    def collect(self, paginator):
        async def collect():
            return [item async for item in paginator]

        return self.run(collect())

    def gather(self, *functions):
        async def gather():
            return await asyncio.gather(*(function() for function in functions))

        return self.run(gather())

    def callback(self, function):
        async def callback(*args):
            return function(*args)

        return callback


@pytest.fixture(scope="session")
def mock_server():
    return MockServer()


@pytest.fixture
def server(mock_server):
    mock_server.reset()
    return mock_server


@pytest.fixture(params=[SyncRunner, AsyncRunner], ids=["sync", "async"])
def runner(request):
    return request.param()


@pytest.fixture
def create_client(runner, server):
    def create(**options):
        return runner.Avero("avk_live_test", **{"base_url": server.url, **options})

    return create


@pytest.fixture
def create_sign_in(runner, server):
    def create(**options):
        defaults = {"client_id": "app", "client_secret": "secret", "base_url": server.url}
        return runner.SignIn(
            "http://localhost:3000/callback",
            ["identity", "inventory"],
            **{**defaults, **options},
        )

    return create
