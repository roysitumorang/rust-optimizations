use divan::{AllocProfiler, Bencher, black_box};
use reuse::*;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench_group]
mod read_10_000_lines {
    use super::*;
    fn text() -> String {
        "2026-12-30 GET /orders/123 200 12ms\n".repeat(10_000)
    }
    #[divan::bench]
    fn lines(b: Bencher) {
        let t = text();
        b.bench(|| longest_lines(black_box(t.as_bytes())).unwrap());
    }
    #[divan::bench]
    fn reused_buffer(b: Bencher) {
        let t = text();
        b.bench(|| longest_reused(black_box(t.as_bytes())).unwrap());
    }
}

#[divan::bench_group]
mod render_1000_rows {
    use super::*;
    fn rows() -> Vec<(u64, u64)> {
        (0..1000).map(|i| (i, i * 37)).collect()
    }
    #[divan::bench]
    fn new_buffer(b: Bencher) {
        let rows = rows();
        b.bench(|| {
            let mut buf = String::new();
            render(&mut buf, black_box(&rows));
            black_box(buf.as_str()).len()
        });
    }
    #[divan::bench]
    fn pooled(b: Bencher) {
        let (rows, pool) = (rows(), Pool::new(4, 64 << 10));
        b.bench(|| {
            let mut buf = pool.get();
            render(&mut buf, black_box(&rows));
            black_box(buf.as_str()).len()
        });
    }
}
