use compiler::*;
use divan::{Bencher, black_box};

fn main() {
    divan::main();
}

#[divan::bench_group]
mod add_4096 {
    use super::*;
    #[divan::bench]
    fn indexed(b: Bencher) {
        let (mut x, y) = (vec![1u32; 4096], vec![2u32; 4096]);
        b.bench_local(|| add_indexed(black_box(&mut x), black_box(&y)));
    }
    #[divan::bench]
    fn zip(b: Bencher) {
        let (mut x, y) = (vec![1u32; 4096], vec![2u32; 4096]);
        b.bench_local(|| add_zip(black_box(&mut x), black_box(&y)));
    }
}

#[divan::bench_group]
mod sum_f32_4096 {
    use super::*;
    #[divan::bench]
    fn plain(b: Bencher) {
        let v = vec![1.5f32; 4096];
        b.bench(|| sum_f32(black_box(&v)));
    }
    #[divan::bench]
    fn lanes(b: Bencher) {
        let v = vec![1.5f32; 4096];
        b.bench(|| sum_f32_lanes(black_box(&v)));
    }
}

#[divan::bench_group]
mod discount_1000 {
    use super::*;
    #[divan::bench]
    fn dynamic(b: Bencher) {
        let v: Vec<u64> = (0..1000).collect();
        let d: Box<dyn Discount + Sync> =
            if v.len() == 1 { Box::new(Percent(5)) } else { Box::new(Fixed(5)) };
        b.bench(|| total_dyn(black_box(&v), black_box(d.as_ref())));
    }
    #[divan::bench]
    fn generic(b: Bencher) {
        let v: Vec<u64> = (0..1000).collect();
        b.bench(|| total_generic(black_box(&v), black_box(&Fixed(5))));
    }
}
