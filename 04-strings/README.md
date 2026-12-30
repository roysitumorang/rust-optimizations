# 4. Strings and bytes

Code: [`lib.rs`](src/lib.rs) · `cargo bench -p strings`

## Append, do not rebuild

| Join 1,000 parts | Time | Memory | Allocations |
|---|---|---|---|
| `out = format!("{out}{p},")` | 110 µs | 9.0 MB | 1,999 |
| `push_str` into a reserved `String` | 2.5 µs | 6 KB | 1 |

The first one copies everything written so far, every time. Twice the parts cost four times the work.

## Write into a buffer you already have

```rust
buf.clear();
write!(buf, "user:{id}")?;   // use std::fmt::Write
```

33 ns with `format!`, 14 ns with a reused buffer. Useful in a hot loop, not worth it once per request.

## `Cow`: copy only when needed

```rust
fn normalize(email: &str) -> Cow<'_, str>
```

Most emails are already lower case. Then `Cow` returns the borrowed input: 7 ns instead of 19 ns, with no allocation. It also makes callers deal with a lifetime, so keep it for paths where the common case is "nothing changes".

## Take only what you use

```rust
line.split(',').nth(2)          // 14 ns, no allocation
line.split(',').collect::<Vec<_>>()[2]  // 59 ns
```

Iterators are lazy. Every `collect` in the middle of a chain is a question: does anybody need this list?

## Parameters

Take `&str`, not `&String` or `String`. Take `impl Into<String>` only when you store the text: a caller that already owns a `String` can then move it in without copying.

## Text is UTF-8

`"naïve".len()` is 6, because `len` counts bytes. `&s[0..3]` panics if it cuts a character, so use `s.get(0..3)` for positions you did not compute yourself. For protocols and logs, work on `&[u8]` and skip the validity check until you need text.

## Exercise

`join_format` makes 1,999 allocations for 1,000 parts. Why almost two for each, not one?

Next: [Ownership](../05-ownership/)
