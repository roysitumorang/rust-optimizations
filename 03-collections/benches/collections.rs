use collections::*;
use divan::{AllocProfiler, Bencher, black_box};

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench_group]
mod build_10_000 {
    use super::*;
    #[divan::bench]
    fn growing() -> Vec<u64> {
        collections::growing(black_box(10_000))
    }
    #[divan::bench]
    fn preallocated() -> Vec<u64> {
        collections::preallocated(black_box(10_000))
    }
    #[divan::bench]
    fn collected() -> Vec<u64> {
        collections::collected(black_box(10_000))
    }
}

#[divan::bench_group]
mod count_words {
    use super::*;
    fn words() -> Vec<&'static str> {
        let base = ["pending", "paid", "shipped", "cancelled", "refunded"];
        (0..10_000).map(|i| base[i * 7 % 5]).collect()
    }
    #[divan::bench]
    fn twice(b: Bencher) {
        let w = words();
        b.bench(|| count_twice(black_box(&w)));
    }
    #[divan::bench]
    fn entry(b: Bencher) {
        let w = words();
        b.bench(|| count_entry(black_box(&w)));
    }
}

#[divan::bench_group]
mod hash_u64 {
    use super::*;
    fn ids() -> Vec<u64> {
        (0..100_000u64).map(|i| i.wrapping_mul(2_654_435_761) % 10_007).collect()
    }
    #[divan::bench]
    fn std_siphash(b: Bencher) {
        let v = ids();
        b.bench(|| sum_std(black_box(&v)));
    }
    #[divan::bench]
    fn fxhash(b: Bencher) {
        let v = ids();
        b.bench(|| sum_fx(black_box(&v)));
    }
}
