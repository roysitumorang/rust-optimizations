# 12. Tail latency

Code: [`lib.rs`](src/lib.rs) · `cargo test -p latency -- --nocapture`

These are simulations, so the results are exact and the same on every machine.

## p99

p99 is the time that 99% of requests do not exceed. Take 980 requests of 10 ms and 20 of 2 seconds:

| Mean | p50 | p99 |
|---|---|---|
| 49.8 ms | 10 ms | 2 s |

The mean describes nobody. If a page makes 20 independent calls, the chance that at least one is slower than p99 is 1 − 0.99²⁰, about 18%.

Rust has no garbage collection pauses. The tail has other causes: queues, locks, blocked runtimes, slow queries.

## Load tests that lie

Many tools wait for a reply before sending the next request. When the server freezes, the tool stops asking, so it records **one** slow request instead of everyone who would have arrived meanwhile. This is called coordinated omission.

1,000 requests, 100 per second, with a single 2-second freeze:

| Tester | p99 |
|---|---|
| Waits for each reply | **1 ms** |
| Fixed rate | **1.9 s** |

Same server, same freeze. Use a tool with a fixed rate, such as [`oha`](https://github.com/hatoo/oha) with `-q` and `--latency-correction`, `vegeta` or `wrk2`. Test only systems you are allowed to test.

## Overload

One worker needs 11 ms, and a request arrives every 10 ms. That is only 10% too much:

| 10,000 requests | p99 | Rejected |
|---|---|---|
| Unlimited queue | **9.9 s** | 0 |
| At most 10 waiting | 121 ms | 899 (9%) |

Without a limit the queue only grows, and in the end **every** user waits, usually longer than their own timeout. The server then works for people who have left. Rejecting 9% quickly with a 503 keeps the service good for the other 91%.

In axum, tower's `load_shed` and `concurrency_limit` layers do this.

## Reducing the tail

- Timeouts everywhere
- Limit concurrency, and reject early
- Retry a limited number of times, with increasing random delays, and only for safe operations
- Move slow work out of the request

## Reporting

Always include the load: "p99 of 20 ms **at 500 requests/s**". Never average p99 values from several servers; merge the histograms, then compute.

## Exercise

Change the work in the queue test from 11 ms to 9 ms. What happens to both p99 values?

Next: [Compiler and build](../13-compiler/)
