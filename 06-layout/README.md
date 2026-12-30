# 6. Type layout

Code: [`lib.rs`](src/lib.rs) · `cargo bench -p layout`

## Field order

Rust reorders fields to reduce padding, so you do not have to. `(bool, u64, bool)` takes 16 bytes; with `#[repr(C)]` it takes 24. Use `repr(C)` only for FFI or a fixed binary format.

## An enum is as large as its largest variant

```rust
enum Bulky { Ping, Ack(u32), Upload([u8; 1024]) }        // 1,028 bytes, even for Ping
enum Slim  { Ping, Ack(u32), Upload(Box<[u8; 1024]>) }   //    16 bytes
```

Box the **rare, large** variant. The same goes for errors: a large error type makes every `Result` large, including the successful ones. Clippy warns about both.

## Free `Option`

`Option<Box<T>>`, `Option<String>` and `Option<NonZeroU64>` are as small as the type inside, because an impossible value stands for `None`. `Option<u64>` has no such value and doubles to 16 bytes.

## Rows or columns

| Sum the prices of 1 million products | Time |
|---|---|
| `Vec<Product>`, 64 bytes each | 2.4 ms |
| One `Vec` per field | 0.27 ms |

The CPU loads memory in lines of 64 bytes. With rows, 56 of them are wasted. Columns suit scans and reports; rows suit code that reads whole records, which is most code.

## False sharing

Two threads, each with its **own** counter, 20 million additions each:

| Counters | Median time |
|---|---|
| Next to each other | 782 ms |
| On separate cache lines | 96 ms |

They share no data, but they share a line, and only one core at a time can write to it.

```rust
#[repr(align(128))]
struct Padded(AtomicU64);
```

Do this for a handful of busy per-thread values. It turns 8 bytes into 128, so never for large arrays. The `crossbeam-utils` crate has a ready-made `CachePadded`.

## Exercise

What is `size_of::<Option<Option<bool>>>()`? Guess, then check.

Next: [Memory and allocators](../07-memory/)
