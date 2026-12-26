# avero-api

JavaScript and TypeScript client for the [Avero API](https://developers.avero.gg/docs).

## Install

Requires Node.js 22 or newer. The package isn't on npm yet, so build it from source:

```sh
git clone https://github.com/ArbiterDesign/avero-api-sdk
cd avero-api-sdk/js
npm install
npm run build
```

Then add it to your project:

```sh
npm install /path/to/avero-api-sdk/js
```

## Usage

Create an API key on the [dashboard](https://developers.avero.gg/dashboard) and set it as `AVERO_KEY`.

```js
import { Avero } from "avero-api"

const avero = new Avero()

const [player] = await avero.players.find("sage")
const stats = await avero.players.stats(player.id)
console.log(`${player.nickname} has a K/D of ${stats.kd}`)
```

Methods are grouped under `players`, `matches`, `stats` and `game`. Field names are the same as in the [API reference](https://developers.avero.gg/docs/players).

### Options

```js
const avero = new Avero(process.env.AVERO_KEY, {
  cache: true,
  timeout: 10_000,
  retries: 3
})
```

| Option    | Default |                                                           |
| --------- | ------- | --------------------------------------------------------- |
| `cache`   | `false` | Cache responses in memory                                 |
| `timeout` | `10000` | Request timeout in milliseconds                           |
| `retries` | `3`     | Retries for rate limits, server errors and network errors |

### Pagination

Match lists and patch notes are paginated. Iterate over them to get every item:

```js
for await (const match of avero.players.matches(player.id, { mode: "3v3v3" })) {
  console.log(match.result, match.kills)
}
```

Use `take(40)` for the first 40 items, or `page(2)` for a single page.

### Errors

Failed requests throw an `AveroError` with a `status`, `code` and `message`.

```js
import { AveroError } from "avero-api"

try {
  await avero.players.get(id)
} catch (error) {
  if (error instanceof AveroError && error.code === "not_found") {
    console.log("No player with that ID")
  } else {
    throw error
  }
}
```

Error codes are listed in the [docs](https://developers.avero.gg/docs/errors). The client also uses `timeout` and `network_error`, with a status of 0.

### Sign in with Avero

```js
import { SignIn } from "avero-api"

const signIn = new SignIn({
  redirectUrl: "https://yoursite.com/callback",
  scopes: ["identity", "inventory"]
})

app.get("/login", async (req, res) => {
  const { url, pending } = await signIn.start()
  req.session.pending = pending
  res.redirect(url)
})

app.get("/callback", async (req, res) => {
  const tokens = await signIn.finish(req.query, req.session.pending)
  await saveTokens(tokens)
  res.redirect("/")
})
```

`signIn.player()` returns a client for a signed-in player. It refreshes their tokens and passes the new ones to your callback.

```js
const player = signIn.player(tokens, saveTokens)
const inventory = await player.inventory()
```

The client ID and secret are read from `AVERO_CLIENT_ID` and `AVERO_CLIENT_SECRET`. See the [guide](https://developers.avero.gg/docs/sdks#sign-in-with-avero) for a full example.

## License

MIT
