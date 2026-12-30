# 10. Threads

Code: [`lib.rs`](src/lib.rs) · `cargo bench -p concurrency`

The compiler rejects data races. It does not reject deadlocks, contention or queues without a limit.

## Share less

Adding up one million scores with two threads:

| Version | Time |
|---|---|
| One thread | 15 ms |
| Two threads, one `Mutex` around the total | **85 to 137 ms** |
| Two threads, own sums, joined at the end | 7.7 ms |

The shared lock made two threads at least **5 times slower** than one. The range covers the medians of four runs, because contention is also unpredictable.

```rust
thread::scope(|s| {
    let parts: Vec<_> = data.chunks(size).map(|p| s.spawn(move || sum(p))).collect();
    parts.into_iter().map(|h| h.join().unwrap()).sum()
})
```

`thread::scope` lets threads borrow local data, so no `Arc` is needed.

## Threads have a price

| Items | One thread | Two threads |
|---|---|---|
| 100 | 1.5 µs | 63 µs |
| 10,000 | 148 µs | 146 µs |

Below about 150 µs of work, splitting gained nothing here. For larger data, [rayon](https://docs.rs/rayon) keeps its threads ready: change `iter()` to `par_iter()` and measure. Do not call it directly inside an async handler; see lesson 11.

## Locks

- Hold them briefly. Compute first, then lock.
- Watch hidden lifetimes: in `match map.lock().unwrap().get(k) { ... }` the lock is held for the **whole** `match`. Copy the value into a variable first.
- Several locks: always take them in the same order.
- `RwLock` is not automatically faster. It helps when many threads read for a long time.
- A counter needs an atomic, not a `Mutex`.

## Limit everything

`for_each_limited` runs a job for many items with at most `workers` threads, and stops starting new ones after the first error.

An unbounded `channel()` is a memory leak that waits for a busy day. `sync_channel(n)` makes the producer wait, and `try_send` lets it say no.

## Exercise

In `for_each_limited`, what happens to the other items when `f` **panics** for one of them? Write a test.

Next: [Async with Tokio](../11-async/)
