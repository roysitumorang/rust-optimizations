# 14. Capstone

[`report`](src/lib.rs) adds up sales per shop. It is correct, tested and very slow. Make it fast **without changing its output**.

## Start

```bash
cargo test -p capstone
cargo bench -p capstone
```

| 10,000 lines | Time | Peak memory | Allocations |
|---|---|---|---|
| Yours, at the start | 175 ms | 1.8 MB | 2.6 million |
| Reference solution | 0.45 ms | 4 KB | 59 |

## Rules

1. Save the first numbers.
2. Profile **before** every change, and write down what you expect to gain.
3. Change one thing, run the tests, measure, commit.
4. Stop when you reach your goal. Fifty times faster is good; the reference is not a requirement.

The tests compare your version with the reference on 1,000 strange generated inputs. Fast code that is wrong for one odd line is a bug. For even more, point [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) at both functions.

Stuck? Delete the first `allow` line in `lib.rs` and ask `cargo clippy -p capstone`.

## Write it up

```markdown
**Goal:**
**Before / after:** time, memory, allocations
**What the profile showed:**
**Changes, with the gain of each:**
**Tried, but did not help:**
```

The last line is worth as much as the others.

Hints and a walkthrough are in the [solutions](../docs/solutions.md#14-capstone).

## Afterwards

Do the same on a real service: choose one slow endpoint, set a goal, profile it, fix the biggest cost. The [checklist](../docs/checklist.md) helps to choose.

Further reading: [The Rust Performance Book](https://nnethercote.github.io/perf-book/) · [Tokio tutorial](https://tokio.rs/tokio/tutorial) · [Rust API guidelines](https://rust-lang.github.io/api-guidelines/)
