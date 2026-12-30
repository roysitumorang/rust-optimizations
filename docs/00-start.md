# 0. Start here

## First, use a release build

```bash
cargo run --release
```

A debug build of the capstone solution is **9 times slower** than a release build (3.9 ms against 0.44 ms). Many "Rust is slow" reports end here.

## The order that works

1. **Make it correct**, with tests. A fast wrong answer is worthless.
2. **Set a goal**, such as "p99 below 50 ms at 1,000 requests/s using less than 64 MiB". Without one you cannot know when to stop.
3. **Measure** under realistic load.
4. **Fix the biggest cost only.**
5. **Measure again.** Keep the change only if it clearly helped.

## Where time usually goes

For a typical backend, check in this order:

| Look at | Typical win |
|---|---|
| Missing index, N+1 queries, too many rows | 10 to 1,000 times |
| Network round trips, connection reuse | 2 to 50 times |
| Algorithm and data structure | Grows with input size |
| Clones, allocations, unbuffered I/O | Often 1.5 to 10 times in the affected code |
| Layout, compiler flags, `unsafe` | A few percent, sometimes nothing |

These are rules of thumb, not measurements. They explain why the last rows come last. Rust does not make a slow query faster.

## When not to optimise

If a function takes 1% of the time, making it infinitely fast gains 1%. A `clone` that ends a fight with the borrow checker is fine in code that runs once. Write the clever version when a profile asks for it, and leave a comment with the benchmark result.

Some habits cost nothing in clarity, so use them always: take `&str` and `&[T]` as parameters, wrap files in `BufReader` and `BufWriter`, use `entry` on maps, set timeouts, avoid queries inside loops.

## Exercise

Write one goal for a service you run: latency, load and memory. Do you have the numbers to tell whether it is met today?

Next: [Benchmarks](01-benchmarks.md)
