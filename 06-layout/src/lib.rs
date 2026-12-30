//! Lesson 6: type layout and the CPU cache.

use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

/// Keeps the written order, as C does: 24 bytes.
#[repr(C)]
pub struct InOrder {
    pub active: bool,
    pub id: u64,
    pub admin: bool,
}

/// The same fields. Rust may reorder them: 16 bytes.
pub struct Reordered {
    pub active: bool,
    pub id: u64,
    pub admin: bool,
}

/// Every value is as large as the largest variant.
#[allow(clippy::large_enum_variant)] // Clippy warns about this
pub enum Bulky {
    Ping,
    Ack(u32),
    Upload([u8; 1024]),
}

/// The rare large variant moves to the heap.
pub enum Slim {
    Ping,
    Ack(u32),
    Upload(Box<[u8; 1024]>),
}

/// 64 bytes, of which a sum of prices reads 8.
#[derive(Clone, Default)]
pub struct Product {
    pub price: u64,
    pub other: [u64; 7],
}

pub fn sum_rows(products: &[Product]) -> u64 {
    products.iter().map(|p| p.price).sum()
}

/// The same data stored by column.
pub struct Products {
    pub price: Vec<u64>,
    pub other: Vec<[u64; 7]>,
}

pub fn sum_column(products: &Products) -> u64 {
    products.price.iter().sum()
}

/// Two counters on one cache line.
#[derive(Default)]
pub struct Shared([AtomicU64; 2]);

/// Each counter on its own line. 128 because some CPUs fetch lines in pairs.
#[derive(Default)]
#[repr(align(128))]
pub struct Padded(AtomicU64);

fn hammer(a: &AtomicU64, b: &AtomicU64, n: u64) -> u64 {
    thread::scope(|s| {
        for c in [a, b] {
            s.spawn(move || {
                for _ in 0..n {
                    c.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    a.load(Ordering::Relaxed) + b.load(Ordering::Relaxed)
}

pub fn count_shared(n: u64) -> u64 {
    let c = Shared::default();
    hammer(&c.0[0], &c.0[1], n)
}

pub fn count_padded(n: u64) -> u64 {
    let c = [Padded::default(), Padded::default()];
    hammer(&c[0].0, &c[1].0, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU64;

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn sizes() {
        assert_eq!(size_of::<InOrder>(), 24);
        assert_eq!(size_of::<Reordered>(), 16);
        assert_eq!(size_of::<Bulky>(), 1028);
        assert_eq!(size_of::<Slim>(), 16);
        // An impossible value of the inner type encodes `None` for free.
        assert_eq!(size_of::<Option<u64>>(), 16);
        assert_eq!(size_of::<Option<NonZeroU64>>(), 8);
        assert_eq!(size_of::<Option<Box<u8>>>(), 8);
        assert_eq!(size_of::<Option<String>>(), size_of::<String>());
        assert_eq!(size_of::<Padded>(), 128);
    }

    #[test]
    fn rows_and_columns_agree() {
        let rows: Vec<Product> = (0..1000).map(|price| Product { price, ..Default::default() }).collect();
        let cols = Products {
            price: rows.iter().map(|p| p.price).collect(),
            other: rows.iter().map(|p| p.other).collect(),
        };
        assert_eq!(sum_rows(&rows), sum_column(&cols));
    }

    #[test]
    fn counters_agree() {
        assert_eq!(count_shared(10_000), 20_000);
        assert_eq!(count_padded(10_000), 20_000);
    }
}
