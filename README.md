# Rust Optimizations and Best Practices

Make Rust services fast, small and stable, by measuring instead of guessing.

Every claim comes with code you can run: a wasteful version, a better one, and a test or benchmark that shows the difference. You need Rust 1.88 or newer. The few dependencies are ones a real service would use, such as Tokio and Serde.

```bash
git clone https://github.com/roysitumorang/rust-optimizations
cd rust-optimizations
cargo test --workspace    # check every claim about behaviour
cargo bench --workspace   # measure on your machine
```

## Lessons

| # | Lesson | Main idea |
|---|---|---|
| **Basic** | | |
| 0 | [Start here](docs/00-start.md) | When to optimise, and in what order |
| 1 | [Benchmarks](docs/01-benchmarks.md) | Numbers you can trust |
| 2 | [Profiling](docs/02-profiling.md) | Find the real bottleneck |
| 3 | [Collections](03-collections/) | Reserve, `entry`, hashers, hidden capacity |
| 4 | [Strings and bytes](04-strings/) | Build and change text without copying |
| **Intermediate** | | |
| 5 | [Ownership](05-ownership/) | Borrow, move or share instead of `clone` |
| 6 | [Type layout](06-layout/) | Enum size, columns, false sharing |
| 7 | [Memory and allocators](07-memory/) | What the container limit really sees |
| 8 | [Reusing memory](08-reuse/) | Buffers and pools that cannot leak data |
| 9 | [I/O and JSON](09-io-json/) | Buffer, borrow, stream |
| **Advanced** | | |
| 10 | [Threads](10-concurrency/) | Contention, limits, bounded queues |
| 11 | [Async with Tokio](11-async/) | Round trips, blocking, cancellation |
| 12 | [Tail latency](12-latency/) | p99, load tests that lie, overload |
| 13 | [Compiler and build](13-compiler/) | Profiles, vector code, dispatch, PGO |
| 14 | [Capstone](14-capstone/) | Speed up a slow report yourself |

Extras: [coming from Go](docs/from-go.md) · [best practices](docs/best-practices.md) · [review checklist](docs/checklist.md) · [solutions](docs/solutions.md)

## What the measurements showed

| Change | Before | After |
|---|---|---|
| `push_str` instead of `format!` in a loop, 1,000 parts | 110 µs, 9.0 MB | 2.5 µs, 6 KB |
| Borrow 1,000 orders instead of cloning them | 43 µs, 2,001 allocs | 1.3 µs, 0 allocs |
| Pack 2 million short names into one buffer | 108 MB RAM | 44 MB RAM |
| Buffer 10,000 small file writes | 2.5 ms | 0.23 ms |
| Stream JSON instead of `serde_json::Value` | 7.3 MB peak, 4.0 ms | 8 KB peak, 2.2 ms |
| Give two busy counters their own cache line | 782 ms | 96 ms |
| Capstone report, 10,000 lines | 175 ms, 2.6 million allocs | 0.45 ms, 59 allocs |
| Preallocate, then `push` in a loop | 5.9 µs | **5.5 µs, little gain; `collect` takes 1.3 µs** |
| `zip` instead of indexing | 235 ns | **233 ns, no gain** |
| `mimalloc` in an allocation-heavy test | 23 MB, 137 ms | **30 MB, 130 ms: a trade, not a win** |

The last three are here on purpose. Popular advice helped little or not at all, and only measuring revealed it.

> Numbers in this repository come from one small cloud machine (2 vCPUs, Intel Xeon 2.3 GHz, Rust 1.100.1, Linux). Times are medians. Yours will differ. Trust the comparison on **your** hardware, not these values.

## Layout

Each lesson with code is a small crate in its own folder. The rest is in `docs/`. [`alloc-count`](alloc-count/) counts heap allocations, so that tests can protect a win.

Companions: [golang-optimizations](https://github.com/roysitumorang/golang-optimizations) · [java-optimizations](https://github.com/roysitumorang/java-optimizations)

## Licence

See [LICENSE](LICENSE).
