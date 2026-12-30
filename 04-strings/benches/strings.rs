use divan::{AllocProfiler, Bencher, black_box};
use strings::*;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench_group]
mod join_1000 {
    use super::*;
    #[divan::bench]
    fn format(b: Bencher) {
        let parts = vec!["order"; 1000];
        b.bench(|| join_format(black_box(&parts)));
    }
    #[divan::bench]
    fn push(b: Bencher) {
        let parts = vec!["order"; 1000];
        b.bench(|| join_push(black_box(&parts)));
    }
}

#[divan::bench_group]
mod user_key {
    use super::*;
    #[divan::bench]
    fn new_string() -> String {
        key(black_box(123_456))
    }
    #[divan::bench]
    fn reused_buffer(b: Bencher) {
        let mut buf = String::with_capacity(32);
        b.bench_local(|| {
            key_into(&mut buf, black_box(123_456));
            black_box(buf.len())
        });
    }
}

#[divan::bench_group]
mod already_lowercase {
    use super::*;
    #[divan::bench]
    fn always() -> String {
        normalize_always(black_box("roy@example.com"))
    }
    #[divan::bench]
    fn cow() -> usize {
        normalize(black_box("roy@example.com")).len()
    }
}

#[divan::bench_group]
mod one_field {
    use super::*;
    const LINE: &str = "2026-12-30,jakarta-1,PAID,15000,card,web";
    #[divan::bench]
    fn collect() -> Option<&'static str> {
        status_collect(black_box(LINE))
    }
    #[divan::bench]
    fn nth() -> Option<&'static str> {
        status(black_box(LINE))
    }
}
