use concurrency::*;
use divan::{Bencher, black_box};

fn main() {
    divan::main();
}

fn data() -> Vec<u64> {
    (0..1_000_000).collect()
}

const THREADS: usize = 2;

#[divan::bench(sample_count = 30)]
fn one_thread(b: Bencher) {
    let d = data();
    b.bench(|| sum_one_thread(black_box(&d)));
}

#[divan::bench(sample_count = 30)]
fn shared_lock(b: Bencher) {
    let d = data();
    b.bench(|| sum_shared_lock(black_box(&d), THREADS));
}

#[divan::bench(sample_count = 30)]
fn local_sums(b: Bencher) {
    let d = data();
    b.bench(|| sum_local(black_box(&d), THREADS));
}

/// Threads are not free: for tiny input, one is faster.
#[divan::bench(args = [100, 10_000])]
fn small_input_one_thread(b: Bencher, n: u64) {
    let d: Vec<u64> = (0..n).collect();
    b.bench(|| sum_one_thread(black_box(&d)));
}

#[divan::bench(args = [100, 10_000])]
fn small_input_two_threads(b: Bencher, n: u64) {
    let d: Vec<u64> = (0..n).collect();
    b.bench(|| sum_local(black_box(&d), THREADS));
}
