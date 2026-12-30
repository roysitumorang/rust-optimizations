use divan::{AllocProfiler, Bencher, black_box};

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench(sample_count = 10, sample_size = 1)]
fn report(b: Bencher) {
    let input = capstone::sample(10_000);
    b.bench(|| capstone::report(black_box(input.as_bytes())).unwrap());
}

#[divan::bench]
fn reference(b: Bencher) {
    let input = capstone::sample(10_000);
    b.bench(|| capstone::solution::report(black_box(input.as_bytes())).unwrap());
}
