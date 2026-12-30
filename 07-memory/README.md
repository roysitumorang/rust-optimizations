# 7. Memory and allocators

Code: [`lib.rs`](src/lib.rs), [`main.rs`](src/main.rs)

Rust has no garbage collector, so memory use follows your data structures directly. That makes it predictable, but not automatically small.

## The same data, less memory

2 million names of 16 letters, that is 32 MB of text:

```bash
cargo run --release -p memory -- packed
```

| Design | RAM | Per name |
|---|---|---|
| `Vec<String>` | 108 MB | 24-byte handle, block with spare room |
| `Vec<Box<str>>` | 93 MB | 16-byte handle, exact block |
| One `String` plus `Vec<u32>` positions | 44 MB | 4 bytes, no block |

Every small heap block also costs the allocator some bookkeeping, which is why many tiny allocations use more than you add up. `Packed` cannot change or remove a name; that is its price.

Smaller steps, often enough:

- `Box<str>` and `Box<[T]>` for data that never changes after loading
- `u32` ids instead of `usize` or references
- Store repeated text once and keep an id or `Arc<str>`

## Freed is not returned

After dropping all names, the program still held 108 MB. This looks like a leak and is none: glibc keeps freed memory, ready for the next allocation.

| After dropping | Default | `MALLOC_TRIM_THRESHOLD_=131072` |
|---|---|---|
| `Packed` (two large blocks) | 44 MB | 2 MB |
| `Vec<String>` (millions of small blocks) | 108 MB | 108 MB |

Large blocks can go back, but small ones are full of holes and often cannot. So size a container for the **peak**, and lower the peak: stream input, limit concurrency, work in batches.

A real leak keeps growing under a **steady** load. Usual causes in safe Rust: a map or cache without a limit, tasks that never end, an unbounded channel, an `Rc` or `Arc` cycle.

## Another allocator?

```rust
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;
```

`churn` runs four threads that allocate and free blocks of mixed sizes. Average of five runs:

| Allocator | Time | Peak RAM |
|---|---|---|
| glibc | 137 ms | 23 MB |
| mimalloc | 130 ms | 30 MB |

5% faster for 30% more memory, in this test. Other programs behave differently, so test yours under real load and look at **both** columns.

One case deserves special attention: Alpine images use musl, whose allocator has a reputation for being slow with many threads. This repository did not measure it. If you build for musl, compare allocators first.

## Stack

A large local array lives on the stack, 2 MB for a spawned thread by default. Use `vec![0; n]` for anything big or of unknown size.

## Exercise

Run `packed` with and without `MALLOC_TRIM_THRESHOLD_=131072`. What might this setting cost in a program that allocates large buffers all the time?

Next: [Reusing memory](../08-reuse/)
