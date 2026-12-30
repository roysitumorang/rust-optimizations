//! Shows real memory use (RSS), as the kernel and your container limit see it.
//!
//! cargo run --release -p memory -- strings|boxed|packed|churn
//! cargo run --release -p memory --features mimalloc -- churn

use std::hint::black_box;
use std::thread;
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

const N: u32 = 2_000_000;

fn main() {
    println!("start: {}", status("VmRSS:"));
    let start = Instant::now();
    match std::env::args().nth(1).as_deref() {
        Some("strings") => report(memory::strings(memory::sample(N))),
        Some("boxed") => report(memory::boxed(memory::sample(N))),
        Some("packed") => report(memory::packed(memory::sample(N))),
        Some("churn") => churn(),
        _ => {
            eprintln!("usage: memory strings|boxed|packed|churn");
            std::process::exit(2);
        }
    }
    println!("time {:?}", start.elapsed());
}

fn report<T>(data: T) {
    println!("holding the data: {}", status("VmRSS:"));
    drop(black_box(data));
    println!("after dropping it: {}", status("VmRSS:"));
}

/// Threads allocate and free many small blocks of mixed sizes, as servers do.
fn churn() {
    thread::scope(|s| {
        for t in 0..4usize {
            s.spawn(move || {
                let mut slots: Vec<Vec<u8>> = vec![Vec::new(); 10_000];
                let mut x = t + 1;
                for _ in 0..5_000_000 {
                    x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                    let r = x >> 33;
                    slots[r % 10_000] = Vec::with_capacity(16 + r % 1000);
                }
                black_box(&slots);
            });
        }
    });
    println!("peak: {}", status("VmHWM:"));
}

#[cfg(target_os = "linux")]
fn status(field: &str) -> String {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = text.lines().find_map(|l| l.strip_prefix(field));
    let kb: u64 = line.and_then(|l| l.trim().strip_suffix(" kB")?.parse().ok()).unwrap_or(0);
    format!("{} MB", kb / 1024)
}

#[cfg(not(target_os = "linux"))]
fn status(_: &str) -> String {
    "only available on Linux".into()
}
