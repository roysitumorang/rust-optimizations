//! Counts heap allocations per thread, so that tests can protect a win.
//!
//! Using this crate installs its allocator for the whole test program.
//! It is a teaching tool: use it in tests, not in production.
#![allow(unsafe_code)] // a global allocator cannot be written without it

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Calls to `alloc` and `realloc`.
    pub count: u64,
    /// Bytes requested by those calls.
    pub bytes: u64,
    /// Highest number of live bytes above the starting point.
    pub peak: u64,
    /// Bytes still live at the end, for example those in the returned value.
    pub live: u64,
}

thread_local! {
    // `const` and no destructor: safe to touch from inside the allocator.
    static COUNT: Cell<u64> = const { Cell::new(0) };
    static BYTES: Cell<u64> = const { Cell::new(0) };
    static LIVE: Cell<i64> = const { Cell::new(0) };
    static PEAK: Cell<i64> = const { Cell::new(0) };
}

struct Counting;

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn grew(requested: usize, live_change: i64) {
    COUNT.set(COUNT.get() + 1);
    BYTES.set(BYTES.get() + requested as u64);
    LIVE.set(LIVE.get() + live_change);
    PEAK.set(PEAK.get().max(LIVE.get()));
}

// SAFETY: every call is forwarded unchanged to `System`, which upholds the
// contract. The counters never allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size(), layout.size() as i64);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        grew(layout.size(), layout.size() as i64);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        grew(new_size, new_size as i64 - layout.size() as i64);
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.set(LIVE.get() - layout.size() as i64);
        unsafe { System.dealloc(ptr, layout) }
    }
}

/// Runs `f` and reports what it allocated on the current thread.
pub fn measure<T>(f: impl FnOnce() -> T) -> (T, Stats) {
    let (count, bytes, live) = (COUNT.get(), BYTES.get(), LIVE.get());
    PEAK.set(live);
    let out = f();
    let stats = Stats {
        count: COUNT.get() - count,
        bytes: BYTES.get() - bytes,
        peak: (PEAK.get() - live).max(0) as u64,
        live: (LIVE.get() - live).max(0) as u64,
    };
    (out, stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_a_box_and_a_vec() {
        let (_kept, s) = measure(|| {
            drop(vec![0u8; 100]);
            Box::new(1u64)
        });
        assert_eq!(s, Stats { count: 2, bytes: 108, peak: 100, live: 8 });
    }
}
