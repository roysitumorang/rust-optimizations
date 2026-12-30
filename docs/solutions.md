# Solutions

Try first, then compare.

**0, 1, 2.** The answers depend on your project. For lesson 2: compiling the regular expression dominates, because it happens for every line.

**3. Map size.** No. The map would hold 410 KB for five keys, and it was no faster (104 against 107 µs). Estimate the number of **distinct** keys, or leave the hint out.

**4. Two allocations.** `format!` cannot know the final length. It starts with room for the first piece, `out`, and must grow when the next one is added. The very first call starts from empty text, which gives 1,999 instead of 2,000.

**5. Larger items.** No. `Vec<Item>` still won, 10.3 against 15.3 µs, but the gap shrank from 13 times to 1.5. Boxes start to win when large items are moved **repeatedly**, as in sorting or growing without a reserve.

**6. Nested options.** 1 byte. `bool` uses two of 256 values, and each `Option` takes one more.

**7. Trimming.** Memory goes back at once, but must be requested from the kernel again for the next buffer, which costs page faults. Good for a service with rare peaks, bad for one that is always busy.

**8. Missing clear.** `pool_reuses_and_clears` fails: 18 characters instead of 1, because the text begins with `previous customer`. In an API, one user receives another user's data. The compiler cannot see this one.

**9. Full disk.** Only the version with `flush` returns "No space left on device". The other reports success and the data is gone.

**10. Panic in a worker.** The other threads finish **all** remaining items, because `stop` is set only for an `Err`. Then `thread::scope` panics too. If work must stop at once, set the flag from a guard whose `Drop` checks `thread::panicking()`.

**11. Limit of 50.** One request would take 50 database connections. A few such requests empty the pool, and everybody else waits. Batching gives the same speed with one connection.

**12. Enough capacity.** Both are 9 ms and nothing is rejected. A 10% difference in capacity separates 9 ms from almost 10 seconds. Real arrivals are irregular, so queues form well before 100% load: plan for reserve.

**13.** Depends on your CPU.

## 14. Capstone

<details>
<summary>Hints, in order of gain</summary>

1. The regular expression is compiled for every line. Compile it once, before the loop or in a `static LazyLock<Regex>`.
2. `sales.clone()` inside the loop over shops copies every sale once per shop. Use one map from shop to total.
3. `Vec<Box<Sale>>` stores every sale only to add it up. Add while reading.
4. The input is held several times: as bytes, as text, as lines, and as a clone of the lines. Read line by line into one buffer.
5. Now replace the regular expression with `split` and simple byte checks.
6. Look up with `get_mut(&str)` first, and create an owned key only for a new shop.

Measured:

| After | Time | Allocations |
|---|---|---|
| Start | 175 ms | 2.6 million |
| Hint 1 | 15.4 ms | 610,000 |
| Hints 1 and 2 | 2.6 ms | 100,000 |
| All of them | 0.45 ms | 59 |

The first two make it 66 times faster with **simpler** code. The rest needs a hand-written parser. Whether that is worth maintaining depends on your goal from lesson 0.

**Easy to get wrong:** `str::parse::<u64>` accepts `+7`, but the original expression does not. `u8` and `char` also have different ideas of white space, so an invisible character at the end of a line can change the result. The generated tests contain both cases.

</details>
