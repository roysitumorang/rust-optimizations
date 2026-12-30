# 8. Reusing memory

Code: [`lib.rs`](src/lib.rs) · `cargo bench -p reuse`

## Reuse in a loop

```rust
let mut line = String::new();
loop {
    line.clear();                         // `read_line` appends
    if r.read_line(&mut line)? == 0 { break }
    ...
}
```

| Read 10,000 lines | Time | Allocations |
|---|---|---|
| `r.lines()` | 242 µs | One or more per line |
| One reused `String` | 153 µs | A few in total |

`lines()` is nicer to read and fast enough for most files. For untrusted input, limit the length with `Read::take`: a line without an end fills your memory in both versions.

## Let the caller own the buffer

`render(buf: &mut String, rows)` is the simplest form of reuse. No pool, no lock, and the caller decides.

## A pool

| Render 1,000 rows | Time |
|---|---|
| New buffer | 23 µs |
| Pooled buffer | 20 µs |

Only 12% faster. Rust has no garbage collector to relieve, so a pool gains less than in Go or Java. Use one when a profile shows the allocation, or when creating the object is expensive, as with connections.

The pool in this lesson follows three rules:

1. **Clear** a buffer before anyone else gets it
2. **Do not keep giants**: one 50 MB response must not stay forever
3. **Limit** how many are kept

## The mistake Rust prevents

In Go, returning a pooled buffer and still using it compiles, and can send one customer's data to another. Here `Pooled` gives the buffer back in `Drop`, and this does not compile:

```rust
let text: &str = &buf;
drop(buf);            // error[E0505]: cannot move out of `buf` because it is borrowed
println!("{text}");
```

The documentation of `Pool` contains this example as a `compile_fail` test, so CI proves it stays impossible.

What the compiler does **not** check is rule 1. A forgotten `clear` still leaks data.

## Exercise

Remove `buf.clear()` from `Pooled::drop` and run the tests. What would a user of your API see?

Next: [I/O and JSON](../09-io-json/)
