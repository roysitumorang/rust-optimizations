# 11. Async with Tokio

Code: [`lib.rs`](src/lib.rs) · `cargo test -p async-lesson -- --nocapture`

Async is for **waiting** on many things at once. It does not make computing faster.

## Save round trips

50 prices from a pretend database with a 1 ms round trip:

| Version | Time | Round trips |
|---|---|---|
| `for id in ids { db.price(id).await }` | 100 ms | 50 |
| Ten at once | 10 ms | 50 |
| One query: `WHERE id = ANY($1)` | 2 ms | 1 |

An `.await` in a loop is still one after another. Concurrency hides the N+1 problem, while batching **removes** it. (Tokio's timer rounds up, so 1 ms becomes about 2. The tests use a virtual clock and see 50, 5 and 1 ms.)

## Limit concurrency

`total_concurrent` waits for a `Semaphore` permit **before** it spawns, so the number of tasks is limited too. Match the limit to the system behind it, such as your database pool. `join_all` over 10,000 requests has no limit at all.

## Never block the runtime

A task gives up its thread only at an `.await`. Beside a job that blocks for 200 ms, a task that wants to run every 5 ms saw these pauses:

| Job | Longest pause |
|---|---|
| Runs directly | 200 ms |
| `spawn_blocking` | 6 ms |

As a rule of thumb, move anything above 10 to 100 µs of computing away: password hashing, compression, large JSON, `std::fs`. Limit it as well, since Tokio allows 512 blocking threads by default, far more than you have cores.

## Any `.await` can be the last

A timeout or a closed connection **drops** the future, and the code after that `.await` never runs:

```rust
a.from.fetch_sub(amount, SeqCst);
notify().await;                     // cancelled here: the money is gone
a.to.fetch_add(amount, SeqCst);
```

The test loses 30 exactly like this. Put changes that belong together into **one database transaction**, which rolls back by itself. For work that must finish, use `tokio::spawn`; dropping the handle does not stop the task. It still dies with the process, so shut down gracefully.

## Large futures

Local variables that live across an `.await` are stored in the future. A 16 KB array made it 16,504 bytes, against 144 with a `Vec`. With 10,000 connections that is 165 MB or 1.4 MB before any work, although the `Vec` version still needs its heap buffer while it runs. Drop buffers before you wait for long.

## Also

- Use `std::sync::Mutex` for short sections, but never hold its guard across an `.await`. Clippy warns.
- One `reqwest::Client` and one database pool for the whole program. Both are cheap to clone.
- A timeout on every outgoing call.
- Test with `#[tokio::test(start_paused = true)]`: exact times, no waiting.

## Exercise

Raise the limit in the test from 10 to 50. The time falls to 1 ms. Why might you still not do this in production?

Next: [Tail latency](../12-latency/)
