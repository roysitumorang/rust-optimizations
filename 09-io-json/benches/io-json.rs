use divan::{AllocProfiler, Bencher, black_box};
use io_json::*;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

#[divan::bench_group]
mod write_10_000_lines_to_a_file {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::io::{Seek, SeekFrom};

    fn file(name: &str) -> File {
        let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        let f = OpenOptions::new().read(true).write(true).create_new(true).open(&path).unwrap();
        let _ = std::fs::remove_file(&path); // Unix keeps the open file usable
        f
    }
    #[divan::bench]
    fn unbuffered(b: Bencher) {
        let mut f = file("unbuffered");
        b.bench_local(|| {
            f.seek(SeekFrom::Start(0)).unwrap();
            write_unbuffered(&f, 10_000).unwrap();
        });
    }
    #[divan::bench]
    fn buffered(b: Bencher) {
        let mut f = file("buffered");
        b.bench_local(|| {
            f.seek(SeekFrom::Start(0)).unwrap();
            write_buffered(&f, 10_000).unwrap();
        });
    }
}

#[divan::bench_group]
mod json_10_000_orders {
    use super::*;
    #[divan::bench]
    fn value(b: Bencher) {
        let j = sample(10_000);
        b.bench(|| total_value(black_box(&j)).unwrap());
    }
    #[divan::bench]
    fn owned(b: Bencher) {
        let j = sample(10_000);
        b.bench(|| total_owned(black_box(&j)).unwrap());
    }
    #[divan::bench]
    fn borrowed(b: Bencher) {
        let j = sample(10_000);
        b.bench(|| total_borrowed(black_box(&j)).unwrap());
    }
    #[divan::bench]
    fn streamed(b: Bencher) {
        let j = sample(10_000);
        b.bench(|| total_streamed(black_box(&j[..])).unwrap());
    }
}
