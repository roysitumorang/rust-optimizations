//! Lesson 10: threads, locks and limits, with the standard library only.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{TrySendError, sync_channel};
use std::sync::{Mutex, PoisonError};
use std::thread;

/// Stands in for real work on one item.
pub fn score(x: u64) -> u64 {
    (0..20).fold(x, |a, i| (a ^ (a >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(i)) & 0xFF
}

pub fn sum_one_thread(data: &[u64]) -> u64 {
    data.iter().map(|x| score(*x)).sum()
}

/// Correct, but the threads queue for the lock on every item.
pub fn sum_shared_lock(data: &[u64], threads: usize) -> u64 {
    let total = Mutex::new(0);
    thread::scope(|s| {
        for part in data.chunks(chunk_size(data.len(), threads)) {
            let total = &total;
            s.spawn(move || {
                for x in part {
                    let v = score(*x);
                    *total.lock().unwrap() += v;
                }
            });
        }
    });
    total.into_inner().unwrap()
}

/// Each thread keeps its own sum; they are combined once at the end.
pub fn sum_local(data: &[u64], threads: usize) -> u64 {
    thread::scope(|s| {
        let parts: Vec<_> = data
            .chunks(chunk_size(data.len(), threads))
            .map(|part| s.spawn(move || sum_one_thread(part)))
            .collect();
        parts.into_iter().map(|h| h.join().expect("worker panicked")).sum()
    })
}

fn chunk_size(len: usize, threads: usize) -> usize {
    len.div_ceil(threads.max(1)).max(1)
}

/// Runs `f` for every item on at most `workers` threads. After the first
/// error no new item is started, and that error is returned.
pub fn for_each_limited<T: Sync, E: Send>(
    workers: usize,
    items: &[T],
    f: impl Fn(&T) -> Result<(), E> + Sync,
) -> Result<(), E> {
    let (next, stop, first) = (AtomicUsize::new(0), AtomicBool::new(false), Mutex::new(None));
    thread::scope(|s| {
        for _ in 0..workers.clamp(1, items.len().max(1)) {
            s.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) else { return };
                    if let Err(e) = f(item) {
                        stop.store(true, Ordering::Relaxed);
                        first.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(e);
                    }
                }
            });
        }
    });
    match first.into_inner().unwrap_or_else(PoisonError::into_inner) {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// Offers `jobs` to a queue that nobody empties, and returns how many fit.
/// A full bounded queue says no; an unbounded one takes memory until it crashes.
pub fn accepted_by_bounded_queue(jobs: usize, capacity: usize) -> usize {
    let (tx, _rx) = sync_channel(capacity);
    (0..jobs).take_while(|j| !matches!(tx.try_send(*j), Err(TrySendError::Full(_)))).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn sums_agree() {
        for len in [0, 1, 7, 10_000] {
            let data: Vec<u64> = (0..len).collect();
            let want = sum_one_thread(&data);
            for threads in [0, 1, 3, 8] {
                assert_eq!(sum_shared_lock(&data, threads), want);
                assert_eq!(sum_local(&data, threads), want);
            }
        }
    }

    #[test]
    fn limit_is_respected() {
        let (running, peak, done) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
        let items: Vec<u32> = (0..40).collect();
        let r: Result<(), ()> = for_each_limited(4, &items, |_| {
            peak.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            thread::sleep(Duration::from_millis(1));
            running.fetch_sub(1, Ordering::SeqCst);
            done.fetch_add(1, Ordering::SeqCst);
            Ok(())
        });
        assert!(r.is_ok());
        assert_eq!(done.into_inner(), 40);
        assert!(peak.into_inner() <= 4);
    }

    #[test]
    fn stops_after_an_error() {
        let done = AtomicUsize::new(0);
        let items: Vec<u32> = (0..10_000).collect();
        let r = for_each_limited(2, &items, |i| {
            done.fetch_add(1, Ordering::Relaxed);
            thread::sleep(Duration::from_micros(50));
            if *i == 3 { Err("item 3 failed") } else { Ok(()) }
        });
        assert_eq!(r, Err("item 3 failed"));
        assert!(done.into_inner() < 10_000);
        assert_eq!(for_each_limited(2, &[] as &[u32], |_| Err("never called")), Ok(()));
    }

    #[test]
    fn bounded_queue_pushes_back() {
        assert_eq!(accepted_by_bounded_queue(1000, 10), 10);
        assert_eq!(accepted_by_bounded_queue(5, 10), 5);
    }
}
