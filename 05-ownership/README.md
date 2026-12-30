# 5. Ownership

Code: [`lib.rs`](src/lib.rs) · `cargo bench -p ownership`

## Ask for the least you need

| The function | Parameter |
|---|---|
| reads | `&T`, `&str`, `&[T]` |
| changes in place | `&mut T` |
| stores or consumes | `T` |

`total_owned(orders: Vec<Order>)` only reads, but forces its callers to clone:

| Sum 1,000 orders | Time | Allocations |
|---|---|---|
| Clone, then sum | 43 µs | 2,001 |
| Borrow | 1.3 µs | 0 |

A `clone` copies everything inside: every order, its name and its items.

## Move out with `take`

You cannot move a field out of `&mut self`, so many people clone it. Leave an empty value behind instead:

```rust
pub fn flush(&mut self) -> Vec<Order> {
    std::mem::take(&mut self.pending)
}
```

For 100 orders: 0 allocations instead of 201. `Option::take` and `mem::replace` do the same for other types.

## Share with `Arc`

| Send 10 KB to 100 subscribers | Time | Memory |
|---|---|---|
| `String`, cloned | 17 µs | 1 MB |
| `Arc<str>` | 0.7 µs | 12 KB |

Cloning an `Arc` only adds one to a counter. That counter is shared, so many threads cloning the **same** `Arc` in a tight loop compete for it. Clone once per task, then borrow.

## Values before boxes

| Build 1,000 items of 64 bytes | Time | Allocations |
|---|---|---|
| `Vec<Item>` | 1.1 µs | 1 |
| `Vec<Box<Item>>` | 13 µs | 1,001 |

Coming from Go or Java, a box looks harmless. It is an allocation, and a jump to another place in memory on every read. Good reasons for a box: recursive types, `dyn Trait`, and rare large enum variants (lesson 6).

## When to clone

In setup code, in tests, and wherever lifetimes would spread through half the program for a cost nobody can measure. A cheap clone is better than a clever design. Just know what each one costs.

## Exercise

Make `Item` 512 bytes by changing `rest` to `[u64; 62]`. Do boxes win now?

Next: [Type layout](../06-layout/)
