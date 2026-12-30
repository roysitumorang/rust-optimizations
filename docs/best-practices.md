# Best practices

Habits that keep a Rust service stable. Most bring more than any micro-optimisation.

## Errors

```rust
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("order {0} not found")]
    NotFound(u64),
    #[error("cannot read order {id}")]
    Read { id: u64, #[source] source: std::io::Error },
}
```

- Libraries: an enum with `thiserror`, so callers can match. Applications: `anyhow` with `.context("load order")`.
- No `unwrap` on anything from outside. `expect("why this cannot fail")` is fine for things you have proven.
- Handle an error **once**: log it or return it, not both.
- Log details on the server, and give clients a general message.
- Do not write `let _ = fallible();` without a comment.

## Make wrong states impossible

- `struct UserId(u64)` instead of a plain `u64`. It costs nothing at run time.
- An enum with data instead of three `bool` fields.
- Check input once at the edge, and turn it into a type that is always valid.
- `#[must_use]` on results that nobody should ignore.

## A server that stops cleanly

```rust
#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(TimeoutLayer::with_status_code(StatusCode::GATEWAY_TIMEOUT, Duration::from_secs(10)));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app).with_graceful_shutdown(shutdown()).await
}

async fn shutdown() {
    use tokio::signal::unix::{SignalKind, signal};
    let mut term = signal(SignalKind::terminate()).expect("cannot listen for SIGTERM");
    tokio::select! {
        _ = term.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}
```

This needs `axum`, `tower-http` and `tokio`. It was compiled and run once with axum 0.8 and tower-http 0.7, but is not part of this repository's CI. Without the shutdown part, every deploy cuts off running requests. `axum::serve` waits for them without a limit, so your platform's kill timeout is the final word.

## Limits

Everything that can grow needs a maximum: request bodies, page sizes, tasks, channels, caches, retries, connections. Unlimited means "until it crashes".

## `unsafe`

- This workspace denies it. Only `alloc-count` opts out, because an allocator cannot be written without it.
- Keep it small, behind a safe function, with a `// SAFETY:` comment that says why it is correct.
- Run its tests with [Miri](https://github.com/rust-lang/miri).

## Dependencies

- Each one costs build time, binary size and trust. `cargo tree` shows what you really pull in.
- Switch off default features you do not use.
- Commit `Cargo.lock`, and run `cargo audit` in CI.

## Observability

- `tracing` with a request ID. No passwords, tokens or personal data.
- Measure rate, errors and duration (p50, p99) for every endpoint and every upstream.
- Export RSS, running tasks and pool waits. A task count that only goes up is a leak.

## Tests and CI

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --locked
cargo audit
```

`proptest` or `cargo-fuzz` for parsers, `start_paused` for time, `compile_fail` for mistakes that must stay impossible, allocation counts for wins you want to keep.
