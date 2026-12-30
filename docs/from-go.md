# Coming from Go

What changes for performance when you already know Go.

| In Go | In Rust |
|---|---|
| Escape analysis decides stack or heap | You decide: a value stays where it is, and `Box`, `Vec`, `String`, `Arc` allocate |
| `GOGC`, `GOMEMLIMIT` | Nothing to tune. Memory is freed when its owner goes out of scope |
| `sync.Pool` | Usually not needed; reuse one buffer (lesson 8) |
| `-race` | The compiler rejects data races in safe code |
| `[]byte` slice keeps the whole array alive | A `&[u8]` cannot outlive its owner. `Bytes` and `Vec` capacity can still hold too much |
| `strings.Builder` | `String` is already one |
| `bufio` needed for files | The same: `BufReader`, `BufWriter` |
| `go func()` | `tokio::spawn`, or `thread::spawn` for computing |
| `ctx` cancels, code checks it | Dropping the future cancels, at the next `.await` |
| `errgroup` with `SetLimit` | `JoinSet` with a `Semaphore` |
| `pprof` built in | samply, dhat, tokio-console (lesson 2) |
| `testing.B`, `AllocsPerRun` | divan or criterion, and `alloc-count` in this repository |

## Three surprises

**Goroutines may block, async tasks may not.** Go moves other goroutines to another thread when one of them computes or reads a file. Tokio cannot, so a blocking call freezes its neighbours. See [lesson 11](../11-async/).

**Assignment moves.** `let b = a;` copies the 24 bytes of a `Vec`, never its contents, and `a` is gone. Only `.clone()` copies everything, so expensive copies are visible in the source.

**Debug builds are very slow.** Go has one build mode. Rust needs `--release` before you compare anything.

## Is it faster than Go?

Compare your own workload. The Go and Rust capstones do similar work, but their slow versions waste time in different ways and the tests ran on different machines, so the numbers in the two repositories do not answer this.

A typical service that waits for a database will show a similar p50 in both languages. Expect the difference in memory use, in the tail, and in work that keeps the CPU busy. The price is slower builds and a longer time to learn.
