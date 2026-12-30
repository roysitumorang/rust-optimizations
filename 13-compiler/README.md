# 13. Compiler and build

Code: [`lib.rs`](src/lib.rs) · `cargo bench -p compiler`

## Build profiles

```toml
[profile.release]
lto = "fat"          # optimise across all crates
codegen-units = 1    # one large unit instead of 16
```

| Profile | Binary | Capstone solution | JSON to structs |
|---|---|---|---|
| Debug | 5.3 MB | 3.88 ms | 11.9 ms |
| Release, Cargo's defaults | 525 KB | 0.47 ms | 1.25 ms |
| The settings above | 438 KB | 0.44 ms | 1.30 ms |
| `opt-level = "z"`, `panic = "abort"`, `strip` | 329 KB | 0.64 ms | 1.93 ms |

The binary is the program from lesson 7. LTO made it 17% smaller; the times moved about as much as noise. It also makes builds slower, so give it to the release build only. Optimising for size cost about 45% of speed here, which is rarely worth it on a server.

**`panic = "abort"` in a server:** Tokio normally catches a panic in one task and keeps going. With `abort`, one bug in one request stops the whole process.

## Vector instructions

| Sum 4,096 `f32` | Time |
|---|---|
| `iter().sum()` | 2.13 µs |
| Eight separate sums | 0.26 µs |

Eight times faster without `unsafe`. Changing the order of float additions can change the last digits, so the compiler may not do this for you. Integers have no such problem and are vectorised automatically.

`-C target-cpu=native` made the second one 12% faster and changed nothing else. The binary may crash with "illegal instruction" on an older CPU, so do not use it for images that run on different machines.

## Bounds checks

`zip` instead of indexing is popular advice:

| Add 4,096 `u32` | Time |
|---|---|
| `a[i] + b[i]` | 235 ns |
| `zip` | 233 ns |

No gain: the optimiser had already solved it. Prefer `zip` because it cannot be out of range, not for speed. `get_unchecked` trades a check that you often cannot measure for possible memory corruption. This repository never needed it.

## `dyn` or generics

1,000 discounts: 1.3 µs through `&dyn Discount`, 0.48 µs with a generic. That is less than 1 ns per call. It matters in a tight loop and nowhere else. Generics are compiled once per type, so they cost build time and binary size.

## Overflow

Integer overflow panics in debug builds and silently **wraps** in release builds. For money and sizes, say what you want: `checked_add`, `saturating_add`, or `overflow-checks = true` in the release profile.

## Profile-guided optimisation

PGO compiles your program again with a recording of a real run. [cargo-pgo](https://github.com/Kobzol/cargo-pgo) automates it:

```bash
rustup component add llvm-tools
cargo install cargo-pgo
cargo pgo build     # then run it under realistic load
cargo pgo optimize build
```

**Not measured here**, because the matching LLVM tools were not available on the test machine. Try it last, when your code has settled.

## Exercise

Run `RUSTFLAGS="-C target-cpu=native" cargo bench -p compiler`. Which results change on your CPU?

Next: [Capstone](../14-capstone/)
