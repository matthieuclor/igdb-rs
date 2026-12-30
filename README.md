# igdb-rs

Async Rust client for the [IGDB](https://www.igdb.com) API v4, with Twitch authentication handled for you, an Apicalypse query builder, typed responses and a single error type.

## Features

- Twitch app access token requested on first use, cached, renewed before it expires and once more if IGDB answers `401`
- Apicalypse query builder: `fields`, `exclude`, `search`, `where`, `sort`, `limit`, `offset`, plus `quote` and `list` helpers for filters
- Typed endpoints for games, covers, artworks, screenshots, platforms, platform logos, genres, themes, game modes, player perspectives, franchises, collections, keywords, companies, involved companies, release dates, game videos, websites, alternative names and search, each with `query` and `count`
- Any other endpoint through `client.endpoint::<T>("name")`, with your own type or `serde_json::Value`
- Expanded references (`cover.image_id`) or plain ids with the `Ref<T>` enum
- Unix timestamps as `time::OffsetDateTime`
- Image URL helpers for every IGDB size, with the `_2x` variant
- Configurable timeout and HTTP client (proxy, connection settings), dedicated rate limit error with `Retry-After`
- `reqwest` with `rustls`, no OpenSSL; its `Client` is only part of the public API to provide your own

## Installation

The crate is not published on crates.io yet. Add it from Git:

```toml
[dependencies]
igdb-rs = { git = "https://github.com/matthieuclor/igdb-rs" }
```

or from a local checkout:

```bash
cargo add --path ../igdb-rs
```

The client is async and needs a Tokio runtime.

## Authentication

IGDB uses Twitch accounts. Create an application in the [Twitch developer console](https://dev.twitch.tv/console/apps) with the **Confidential** client type (any redirect URL, for example `http://localhost`, it is never used), then copy its **Client ID** and generate a **Client Secret**.

The client exchanges them for an app access token with the client credentials flow. The secret is sent in the request body, never in a URL, and network errors are stripped of their URL. `Client` implements `Debug` without the secret or the token.

Never commit these credentials. Load them from the environment instead.

## Usage

```rust,no_run
use std::time::Duration;

use igdb_rs::{Client, ImageSize, Order, Query, image_url_2x, list, quote};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(std::env::var("IGDB_CLIENT_ID")?, std::env::var("IGDB_CLIENT_SECRET")?)
        .timeout(Duration::from_secs(10));

    let query = Query::new()
        .fields(["name", "slug", "first_release_date", "cover.image_id"])
        .filter(format!("platforms = {} & total_rating_count > 20", list([19])))
        .sort("total_rating_count", Order::Desc)
        .limit(50);
    let games = client.games().query(&query).await?;

    for game in &games {
        let cover = game.cover.as_ref().and_then(|cover| cover.expanded());
        if let Some(image_id) = cover.and_then(|cover| cover.image_id.as_deref()) {
            println!("{:?}: {}", game.name, image_url_2x(image_id, ImageSize::CoverBig));
        }
    }

    let found = client
        .games()
        .query(&Query::new().fields(["name"]).search("zelda").limit(10))
        .await?;
    println!("{} results", found.len());

    let total = client
        .games()
        .count(&Query::new().filter(format!("name ~ {}*", quote("Super Mario"))))
        .await?;
    println!("{total} Super Mario games");

    Ok(())
}
```

### Custom HTTP client

Requests are sent with a default `reqwest::Client`. Pass your own, built with the same major version of `reqwest`, to route the requests to IGDB and Twitch through a proxy for example:

```rust,no_run
# fn example() -> Result<(), Box<dyn std::error::Error>> {
let http = reqwest::Client::builder()
    .proxy(reqwest::Proxy::all("http://127.0.0.1:8080")?)
    .build()?;
let client = igdb_rs::Client::new("id", "secret").http_client(http);
# Ok(())
# }
```

## API

| Method | Item type |
| --- | --- |
| `client.games()` | `Game` |
| `client.covers()`, `artworks()`, `screenshots()`, `platform_logos()` | `Image` |
| `client.platforms()` | `Platform` |
| `client.genres()`, `themes()`, `game_modes()`, `player_perspectives()`, `franchises()`, `collections()`, `keywords()` | `Named` |
| `client.companies()` | `Company` |
| `client.involved_companies()` | `InvolvedCompany` |
| `client.release_dates()` | `ReleaseDate` |
| `client.game_videos()` | `GameVideo` |
| `client.websites()` | `Website` |
| `client.alternative_names()` | `AlternativeName` |
| `client.search()` | `SearchResult` |
| `client.endpoint::<T>("name")` | any `T: DeserializeOwned` |

Each returns an `Endpoint<T>` with:

- `query(&Query) -> Vec<T>`: sends the query to `/v4/<endpoint>`
- `count(&Query) -> u64`: sends only its `search` and `where` clauses to `/v4/<endpoint>/count`

IGDB only returns the fields you ask for, so every field of the typed models is optional except `id`. A reference is `Ref::Id(id)` unless you expand it in `fields` (`cover.image_id`, `platforms.name`), in which case it is `Ref::Expanded(value)`; `Ref::expanded()` returns the value when there is one.

`filter` takes the raw `where` condition. Strings must be quoted with `quote`, which escapes `"` and `\`; `list` formats ids or quoted strings as `(a,b,c)`. Name filters with `=` are case sensitive, `~` is case insensitive and accepts `*` as a prefix or suffix wildcard.

IGDB allows 4 requests per second and 8 open requests per client.

## Errors

Every call returns `Result<T, igdb_rs::Error>`:

```rust,no_run
# async fn example(client: igdb_rs::Client) {
use igdb_rs::{Error, Query};

match client.games().query(&Query::new().fields(["name"]).limit(1)).await {
    Ok(games) => println!("{games:?}"),
    Err(Error::Auth { message, .. }) => println!("check the Twitch credentials: {message}"),
    Err(Error::Api { status: 400, message }) => println!("invalid query: {message}"),
    Err(Error::RateLimited { retry_after }) => println!("retry in {retry_after:?}"),
    Err(error) => println!("{error}"),
}
# }
```

| Variant | When |
| --- | --- |
| `Error::Auth { status, message }` | Twitch refused the credentials; `message` is its `message` field |
| `Error::Api { status, message }` | IGDB answered with an error status; `message` joins the `title` and `cause` of each error, or is its `message` field, and is empty when the body is not JSON |
| `Error::RateLimited { retry_after }` | IGDB answered 429; `retry_after` comes from the `Retry-After` header |
| `Error::Timeout` | No answer within the timeout (30 seconds by default) |
| `Error::Network(source)` | Connection or TLS failure |
| `Error::Decode(source)` | The body is not the expected JSON, or an `id` is missing |

`Error` implements `std::error::Error` and is `#[non_exhaustive]`, so match it with a fallback arm.

## Development

```bash
cargo test                                 # integration tests and README examples
cargo cov                                  # tests + coverage, fails under 100% lines
cargo clippy --all-targets -- -D warnings
cargo fmt
```

Tests never call the real API: they run against a local [wiremock](https://crates.io/crates/wiremock) server that also stands in for the Twitch token endpoint. Each endpoint is tested with a fixture shaped like real IGDB responses (`tests/fixtures/`), and the typed result is serialized back to check that no field from the fixture was lost. `cargo cov` requires [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov).

## Attribution

Data and images come from [IGDB](https://www.igdb.com), owned by Twitch. Follow the [IGDB terms of use](https://api-docs.igdb.com/#about) when you display them.
