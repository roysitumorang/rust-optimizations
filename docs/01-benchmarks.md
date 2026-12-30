# 1. Benchmarks

## Write one

This repository uses [divan](https://docs.rs/divan), because it reports time and allocations together.

```toml
[dev-dependencies]
divan = "0.1.21"

[[bench]]
name = "ownership"
harness = false
```

```rust
#[global_allocator]
static ALLOC: divan::AllocProfiler = divan::AllocProfiler::system();

fn main() { divan::main(); }

#[divan::bench]
fn borrowed(b: divan::Bencher) {
    let data = orders(1000);                  // setup, not measured
    b.bench(|| total(divan::black_box(&data)));
}
```

`black_box` hides the input from the optimiser. Without it, the compiler may compute the answer while compiling and you measure nothing. The returned value is protected automatically, and the time to drop it is not counted.

```bash
cargo bench -p ownership
```

```text
total_1000_orders   fastest    │ slowest    │ median     │ mean
├─ borrowed         1.255 µs   │ 1.29 µs    │ 1.267 µs   │ 1.268 µs
╰─ cloned           34.79 µs   │ 120.4 µs   │ 43.2 µs    │ 44.36 µs
```

Read the **median**. A large distance between fastest and slowest means noise.

## Compare properly

One run proves nothing. Run both versions several times, in turns. If the difference is smaller than the difference between two runs of the *same* code, treat it as zero, and keep the simpler code.

[criterion](https://docs.rs/criterion) stores earlier results and tests whether a change is significant. It is a good choice when you follow one function over time.

## Traps

- **Too little work.** The first version of the false sharing benchmark in lesson 6 did one million additions. Starting threads and noise hid the effect: 13.3 against 12.9 ms. With 20 million it was 782 against 96 ms.
- **Unrealistic input.** Ten items fit in the CPU cache; ten million do not.
- **Setup inside the measured part.** Build the input before `b.bench`.
- **Counting has a price.** `AllocProfiler` adds a little time to every allocation. Remove it when nanoseconds matter.
- **Comparing versions that do different work.** Test that both give the same result, as this repository does.

## Protect a win

Times vary, but allocation counts are stable, so they make good regression tests. [`alloc-count`](../alloc-count/src/lib.rs) is under 100 lines:

```rust
let (out, stats) = alloc_count::measure(|| preallocated(10_000));
assert_eq!(stats.count, 1);
```

## Exercise

Benchmark one function from your own project with 10 and 10,000 items. Does the cost per item stay the same?

Next: [Profiling](02-profiling.md)
