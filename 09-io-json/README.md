# 9. I/O and JSON

Code: [`lib.rs`](src/lib.rs) · `cargo bench -p io-json`

## `File` has no buffer

Unlike in many languages, a write to `File` or `TcpStream` goes straight to the system.

| 10,000 short lines to a file | Time | System calls |
|---|---|---|
| Direct | 2.5 ms | 10,000 |
| `BufWriter` | 0.23 ms | 15 |

**Always call `flush()`.** Dropping a `BufWriter` flushes too, but throws the error away: a full disk then looks like success.

`println!` in a loop has a similar problem, because it locks the output every time and flushes every line. Lock once: `let mut out = BufWriter::new(io::stdout().lock());`

## Four ways to read JSON

Adding up one field in 10,000 orders, 786 KB:

| Method | Time | Peak memory | Allocations |
|---|---|---|---|
| `serde_json::Value` | 4.0 ms | 7.3 MB | 70,013 |
| Struct with `String` | 1.3 ms | 784 KB | 10,013 |
| Struct with borrowed text | 0.94 ms | 655 KB | 13 |
| Streamed, one order at a time | 2.2 ms | **8 KB** | 2 |

- `Value` needed 9 times the size of the input. Keep it for data whose shape you really do not know.
- A struct with only the fields you need is the best default. Serde skips the rest.
- Streaming was **slower** than reading from memory, but its memory does not grow with the file. Choose it for large files and tight containers.

Reading from a file without a `BufReader` is worse still, because `from_reader` asks for single bytes.

## The borrowing trap

```rust
struct Order<'a> {
    customer: &'a str,        // works until a customer types a quote
}
```

Text with an escape such as `\"` must be changed, so it cannot be borrowed, and parsing **fails**. The tests show it. Use `Cow`, which copies only then:

```rust
#[serde(borrow)]
customer: Cow<'a, str>,
```

## Untrusted input

Limit the body size **before** parsing. `#[serde(deny_unknown_fields)]` finds typing mistakes in configuration files, but makes a public API harder to extend.

## Exercise

Write ten rows to `/dev/full` (Linux) through a `BufWriter`, once with `flush` and once without. Which version notices?

Next: [Threads](../10-concurrency/)
