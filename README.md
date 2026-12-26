# Avero API SDK

JavaScript, Python and Rust clients for the [Avero API](https://developers.avero.gg/docs).

| Language | Folder | Requires |
| --- | --- | --- |
| JavaScript and TypeScript | [js](js) | Node.js 22 or newer |
| Python | [python](python) | Python 3.10 or newer |
| Rust | [rust](rust) | Rust 1.88 or newer |

Install steps, options and error handling are in each folder's readme.

## Usage

Create an API key on the [dashboard](https://developers.avero.gg/dashboard) and set it as `AVERO_KEY`.

```js
import { Avero } from "avero-api"

const avero = new Avero()
const [player] = await avero.players.find("sage")
const stats = await avero.players.stats(player.id)
```

```python
from avero_api import Avero

avero = Avero()
player = avero.players.find("sage")[0]
stats = avero.players.stats(player["id"])
```

```rust
use avero_api::Avero;

let avero = Avero::from_env()?;
let players = avero.players().find("sage").await?;
let stats = avero.players().stats(&players[0].id).await?;
```

Keep your key on your server. Anyone who has it can use up your requests.

## Running the tests

```sh
cd js
npm install
npm test
```

```sh
cd python
pip install -e . pytest
pytest
```

```sh
cd rust
cargo test
```

## Help

- [API reference](https://developers.avero.gg/docs)
- [Support](https://support.arbiter.gg)

## License

MIT
