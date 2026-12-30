# 3. Collections

Code: [`lib.rs`](src/lib.rs) · `cargo bench -p collections`

## Reserve, or better, collect

| Build 10,000 numbers | Time | Allocations |
|---|---|---|
| `Vec::new` and `push` | 5.9 µs | 13 |
| `with_capacity` and `push` | 5.5 µs | 1 |
| `collect` | 1.3 µs | 1 |

Preallocating removed 12 allocations but hardly any time: each `push` still checks whether there is room. `collect` knows the length in advance, so it reserves once, skips those checks and lets the compiler use vector instructions.

So: **use iterators and `collect` when they fit**, and `with_capacity` when they do not. Preallocating still lowers the memory in use, 80 KB instead of 131 KB, because a growing vector doubles.

## Look up once

```rust
*out.entry(word).or_insert(0) += 1;
```

| Count 10,000 words | Time | Allocations |
|---|---|---|
| `contains_key`, then `get_mut`, with `to_string` | 556 µs | 20,002 |
| `entry` with borrowed keys | 107 µs | 2 |

Clippy reports the slow version by itself. Run it before you profile anything.

`entry` needs an owned key. If your map must own `String` keys, try `get_mut(&str)` first and `insert` only when it is missing, as the capstone solution does.

## Hashers

| 100,000 `u64` lookups | Time |
|---|---|
| Default (SipHash) | 1.02 ms |
| `FxHashMap` | 0.27 ms |

The default is slower for a reason: it uses a random key, so an attacker cannot choose inputs that all collide and freeze your server. Use `rustc-hash` only for keys that **no outsider controls**, and only when hashing shows up in a profile.

## Hidden capacity

`truncate`, `clear` and `drain` keep the memory. Ten scores from a list of 100,000 still hold 800 KB:

```rust
scores.truncate(10);
scores.shrink_to_fit();   // before storing it for long
```

## Other choices

- Remove from the front: `VecDeque`, because `Vec::remove(0)` moves everything
- Remove when order does not matter: `swap_remove`
- Sorted output or ranges: `BTreeMap`
- A list that never changes: `Box<[T]>`

## Exercise

`count_entry` gets 10,000 words. Would `HashMap::with_capacity(words.len())` be a good idea?

Next: [Strings and bytes](../04-strings/)
