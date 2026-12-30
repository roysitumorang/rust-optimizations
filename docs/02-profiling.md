# 2. Profiling

A benchmark tells you *how* slow. A profile tells you *where*.

## Keep the function names

Release builds have no line information. This workspace defines a profile with the same optimisations plus names:

```toml
[profile.profiling]
inherits = "release"
debug = "line-tables-only"
```

## CPU

| Tool | Good for |
|---|---|
| [samply](https://github.com/mstange/samply) | Easiest start; opens in the Firefox Profiler |
| [cargo flamegraph](https://github.com/flamegraph-rs/flamegraph) | One picture to share |
| `perf` | Linux; also cache misses and branch misses |

```bash
cargo install samply
cargo build --profile profiling -p memory
samply record target/profiling/memory strings
```

Wide boxes are expensive. Look for what you did not expect: `malloc`, `memcpy`, `clone`, hashing, `fmt`.

Inlining removes functions from the picture. If a cost shows up in the wrong place, add `#[inline(never)]` to the suspect **while you investigate**.

## Memory

- [dhat](https://docs.rs/dhat) shows which line allocated how much, on every platform
- [heaptrack](https://github.com/KDE/heaptrack) does this on Linux without changing the code
- For the number your container limit sees, read `VmRSS` and `VmHWM` in `/proc/self/status`, as lesson 7 does

## Async

A CPU profile does not show waiting. For Tokio:

- [`tracing`](https://docs.rs/tracing) spans, with the time spent in each query and upstream call
- [tokio-console](https://github.com/tokio-rs/console) for tasks that block the runtime or never wake up

If the CPU is idle and requests are slow, look for locks, pool waits and round trips instead.

## Method

1. Profile under realistic load
2. Write down what you expect before you look
3. Take the largest cost and ask: can we **skip** it, do it **once**, or do it **cheaper**?
4. Change one thing and profile again

## Exercise

Profile the capstone benchmark:

```bash
samply record cargo bench --profile profiling -p capstone -- report
```

Which function dominates, and why is it called so often?

Next: [Collections](../03-collections/)
