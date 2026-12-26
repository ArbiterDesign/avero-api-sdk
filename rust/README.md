# avero-api

Rust client for the [Avero API](https://developers.avero.gg/docs).

## Install

```sh
cargo add avero-api --git https://github.com/ArbiterDesign/avero-api-sdk
cargo add tokio --features full
```

Requires Rust 1.88 or newer.

## Usage

Create an API key on the [dashboard](https://developers.avero.gg/dashboard) and set it as `AVERO_KEY`.

```rust,no_run
use avero_api::Avero;

#[tokio::main]
async fn main() -> Result<(), avero_api::Error> {
    let avero = Avero::from_env()?;

    let players = avero.players().find("sage").await?;
    let stats = avero.players().stats(&players[0].id).await?;
    println!("{} has a K/D of {}", players[0].nickname, stats.kd);
    Ok(())
}
```

Methods are grouped under `players()`, `matches()`, `stats()` and `game()`. Field names are the [API reference](https://developers.avero.gg/docs/players)'s in snake case, except `type`, which is `kind`.

### Options

```rust,no_run
# fn main() -> Result<(), avero_api::Error> {
use avero_api::Avero;
use std::time::Duration;

let avero = Avero::builder()
    .key("avk_live_...")
    .cache(true)
    .timeout(Duration::from_secs(5))
    .retries(3)
    .build()?;
# Ok(())
# }
```

| Option | Default | |
| --- | --- | --- |
| `cache` | `false` | Cache responses in memory |
| `timeout` | 10 seconds | Request timeout |
| `retries` | `3` | Retries for rate limits, server errors and network errors |

### Pagination

Match lists and patch notes are paginated. Call `next` to get every item:

```rust,no_run
# async fn example(avero: avero_api::Avero, player_id: &str) -> Result<(), avero_api::Error> {
use avero_api::PlayerMatchesOptions;

let options = PlayerMatchesOptions {
    mode: Some("3v3v3".into()),
    ..Default::default()
};
let mut matches = avero.players().matches(player_id, options);
while let Some(played) = matches.next().await? {
    println!("{} with {} kills", played.result, played.kills);
}
# Ok(())
# }
```

Use `take(40)` for the first 40 items, or `page(2)` for a single page.

### Errors

```rust,no_run
# async fn example(avero: avero_api::Avero, player_id: &str) -> Result<(), avero_api::Error> {
match avero.players().get(player_id).await {
    Ok(player) => println!("{}", player.nickname),
    Err(error) if error.code() == "not_found" => println!("No player with that ID"),
    Err(error) => return Err(error),
}
# Ok(())
# }
```

Error codes are listed in the [docs](https://developers.avero.gg/docs/errors). The client also uses `timeout`, `network_error` and `invalid_response`.

### Sign in with Avero

```rust,no_run
# async fn example(query: avero_api::CallbackParams) -> Result<(), avero_api::Error> {
# async fn save_tokens(tokens: avero_api::Tokens) -> Result<(), std::io::Error> { Ok(()) }
use avero_api::{Scope, SignIn};

let sign_in = SignIn::from_env(
    "https://yoursite.com/callback",
    [Scope::Identity, Scope::Inventory],
)?;

// Send the player to `url` and keep `pending` in their session
let (url, pending) = sign_in.start();

// In the callback
let tokens = sign_in.finish(&query, &pending).await?;

let player = sign_in.player(tokens).on_refresh(save_tokens);
let inventory = player.inventory().await?;
# Ok(())
# }
```

`query` is a `CallbackParams`, which works with extractors such as axum's `Query`. Expired tokens are refreshed for you, and the new ones are passed to `on_refresh`.

The client ID and secret are read from `AVERO_CLIENT_ID` and `AVERO_CLIENT_SECRET`. See the [guide](https://developers.avero.gg/docs/sdks#sign-in-with-avero) for a full example.

## License

MIT
