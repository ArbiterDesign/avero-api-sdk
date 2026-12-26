# avero-api

Python client for the [Avero API](https://developers.avero.gg/docs).

## Install

Requires Python 3.10 or newer. The package isn't on PyPI yet, so install it from GitHub:

```sh
pip install "avero-api @ git+https://github.com/ArbiterDesign/avero-api-sdk#subdirectory=python"
```

## Usage

Create an API key on the [dashboard](https://developers.avero.gg/dashboard) and set it as `AVERO_KEY`.

```python
from avero_api import Avero

avero = Avero()

player = avero.players.find("sage")[0]
stats = avero.players.stats(player["id"])
print(f"{player['nickname']} has a K/D of {stats['kd']}")
```

Methods are grouped under `players`, `matches`, `stats` and `game`. Responses are typed dictionaries, and field names are the same as in the [API reference](https://developers.avero.gg/docs/players).

### Async

`AsyncAvero` has the same methods:

```python
from avero_api import AsyncAvero

async with AsyncAvero() as avero:
    weapons = await avero.game.weapons()
```

### Options

```python
avero = Avero("avk_live_...", cache=True, timeout=10, retries=3)
```

| Option | Default | |
| --- | --- | --- |
| `cache` | `False` | Cache responses in memory |
| `timeout` | `10` | Request timeout in seconds |
| `retries` | `3` | Retries for rate limits, server errors and network errors |

### Pagination

Match lists and patch notes are paginated. Iterate over them to get every item:

```python
for match in avero.players.matches(player["id"], mode="3v3v3"):
    print(match["result"], match["kills"])
```

Use `take(40)` for the first 40 items, or `page(2)` for a single page. With `AsyncAvero`, use `async for`.

### Errors

Failed requests raise an `AveroError` with a `status`, `code` and `message`.

```python
from avero_api import AveroError

try:
    avero.players.get(player_id)
except AveroError as error:
    if error.code != "not_found":
        raise
    print("No player with that ID")
```

Error codes are listed in the [docs](https://developers.avero.gg/docs/errors). The client also uses `timeout` and `network_error`, with a status of 0.

### Sign in with Avero

```python
from avero_api import SignIn

sign_in = SignIn("https://yoursite.com/callback", ["identity", "inventory"])


@app.get("/login")
def login():
    url, session["pending"] = sign_in.start()
    return redirect(url)


@app.get("/callback")
def callback():
    tokens = sign_in.finish(request.args, session.pop("pending", None))
    save_tokens(tokens)
    return redirect("/")
```

`sign_in.player()` returns a client for a signed-in player. It refreshes their tokens and passes the new ones to your callback.

```python
player = sign_in.player(tokens, save_tokens)
inventory = player.inventory()
```

The client ID and secret are read from `AVERO_CLIENT_ID` and `AVERO_CLIENT_SECRET`. See the [guide](https://developers.avero.gg/docs/sdks#sign-in-with-avero) for a full example.

## License

MIT
