use divan::{AllocProfiler, Bencher, black_box};
use ownership::*;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench_group]
mod total_1000_orders {
    use super::*;
    #[divan::bench]
    fn cloned(b: Bencher) {
        let data = orders(1000);
        b.bench(|| total_owned(black_box(&data).clone()));
    }
    #[divan::bench]
    fn borrowed(b: Bencher) {
        let data = orders(1000);
        b.bench(|| total(black_box(&data)));
    }
}

#[divan::bench_group]
mod build_1000_items {
    use super::*;
    #[divan::bench]
    fn values() -> Vec<Item> {
        ownership::values(black_box(1000))
    }
    #[divan::bench]
    #[allow(clippy::vec_box)]
    fn boxes() -> Vec<Box<Item>> {
        ownership::boxes(black_box(1000))
    }
}

#[divan::bench_group]
mod broadcast_10_kb_to_100 {
    use super::*;
    #[divan::bench]
    fn clone(b: Bencher) {
        let msg = "x".repeat(10_000);
        b.bench(|| broadcast_clone(black_box(&msg), 100));
    }
    #[divan::bench]
    fn arc(b: Bencher) {
        let msg = "x".repeat(10_000);
        b.bench(|| broadcast_arc(black_box(&msg), 100));
    }
}
