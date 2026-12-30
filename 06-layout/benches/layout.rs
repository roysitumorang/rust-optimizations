use divan::{Bencher, black_box};
use layout::*;

fn main() {
    divan::main();
}

const N: usize = 1_000_000;

#[divan::bench_group]
mod sum_one_million_prices {
    use super::*;
    #[divan::bench]
    fn rows(b: Bencher) {
        let rows: Vec<Product> = (0..N as u64).map(|price| Product { price, ..Default::default() }).collect();
        b.bench(|| sum_rows(black_box(&rows)));
    }
    #[divan::bench]
    fn columns(b: Bencher) {
        let cols = Products { price: (0..N as u64).collect(), other: vec![[0; 7]; N] };
        b.bench(|| sum_column(black_box(&cols)));
    }
}

#[divan::bench_group(sample_count = 30)]
mod two_threads_20_million_adds {
    use super::*;
    #[divan::bench]
    fn same_cache_line() -> u64 {
        count_shared(black_box(20_000_000))
    }
    #[divan::bench]
    fn separate_lines() -> u64 {
        count_padded(black_box(20_000_000))
    }
}
