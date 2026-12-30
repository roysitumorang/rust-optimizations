# Performance review checklist

**Before anything**
- [ ] There is a goal: latency, load and memory
- [ ] It was measured with `--release`
- [ ] There is a profile, not a feeling
- [ ] Tests protect the current behaviour
- [ ] Clippy is clean

**Database and network**
- [ ] No queries inside loops, and no `.await` in a loop that could be one batch
- [ ] Indexes match the slow queries; plans were checked
- [ ] Only the needed columns and rows are read
- [ ] The pool size is set, and waiting for it is measured
- [ ] HTTP clients are shared and have timeouts

**Memory**
- [ ] Functions that only read take `&str`, `&[T]` or `&T`
- [ ] Each `clone` in a hot path has a reason
- [ ] Vectors kept for long have no large unused capacity
- [ ] Large input is streamed; files are buffered, and writers are flushed
- [ ] Caches, maps and channels have a size limit
- [ ] The container limit covers the measured **peak** (`VmHWM`)

**Threads and async**
- [ ] Nothing blocks the runtime
- [ ] No lock is held across an `.await` or during I/O
- [ ] Every spawned task has a known end, and its result is looked at
- [ ] Concurrency has a limit that suits the system behind it
- [ ] Every `.await` in a multi-step change may be the last one

**Latency**
- [ ] p99 is measured per endpoint, together with the load
- [ ] The load test uses a fixed rate
- [ ] Overload is rejected, not queued forever

**Before merging an optimisation**
- [ ] Both versions were measured several times, and the gain is larger than the noise
- [ ] The gain is worth the extra complexity
- [ ] New `unsafe` has a `SAFETY` comment, a measured reason, and passes Miri
- [ ] A comment explains why the code looks unusual
