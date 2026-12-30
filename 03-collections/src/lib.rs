//! Lesson 3: collections.

use rustc_hash::FxHashMap;
use std::collections::HashMap;

/// Starts empty, so the vector is reallocated again and again as it grows.
pub fn growing(n: u64) -> Vec<u64> {
    let mut out = Vec::new();
    for i in 0..n {
        out.push(i * 2);
    }
    out
}

/// Reserves the exact size once.
pub fn preallocated(n: u64) -> Vec<u64> {
    let mut out = Vec::with_capacity(n as usize);
    for i in 0..n {
        out.push(i * 2);
    }
    out
}

/// `collect` asks the iterator for its length and reserves for you.
pub fn collected(n: u64) -> Vec<u64> {
    (0..n).map(|i| i * 2).collect()
}

/// Hashes every key twice, and copies it for every visit.
#[allow(clippy::all)] // Clippy finds these mistakes by itself: delete this line to see
pub fn count_twice(words: &[&str]) -> HashMap<String, u32> {
    let mut out = HashMap::new();
    for w in words {
        if out.contains_key(&w.to_string()) {
            *out.get_mut(&w.to_string()).unwrap() += 1;
        } else {
            out.insert(w.to_string(), 1);
        }
    }
    out
}

/// Borrows the keys and hashes each one once.
pub fn count_entry<'a>(words: &[&'a str]) -> HashMap<&'a str, u32> {
    let mut out = HashMap::new();
    for w in words {
        *out.entry(*w).or_insert(0) += 1;
    }
    out
}

/// The default hasher resists keys chosen by an attacker.
pub fn sum_std(ids: &[u64]) -> HashMap<u64, u64> {
    let mut out = HashMap::new();
    for id in ids {
        *out.entry(*id).or_insert(0) += 1;
    }
    out
}

/// A faster hasher, only for keys that no outsider controls.
pub fn sum_fx(ids: &[u64]) -> FxHashMap<u64, u64> {
    let mut out = FxHashMap::default();
    for id in ids {
        *out.entry(*id).or_insert(0) += 1;
    }
    out
}

/// Keeps ten items, but also the memory of everything read before.
pub fn top_ten_hoarding(mut scores: Vec<u64>) -> Vec<u64> {
    scores.sort_unstable_by(|a, b| b.cmp(a));
    scores.truncate(10);
    scores
}

/// Gives the unused memory back.
pub fn top_ten(scores: Vec<u64>) -> Vec<u64> {
    let mut top = top_ten_hoarding(scores);
    top.shrink_to_fit();
    top
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc_count::measure;

    #[test]
    fn preallocating_needs_one_allocation() {
        let (a, grow) = measure(|| growing(10_000));
        let (b, pre) = measure(|| preallocated(10_000));
        let (c, col) = measure(|| collected(10_000));
        assert!(a == b && b == c);
        println!("growing {grow:?}\npreallocated {pre:?}");
        assert!(grow.count > 10);
        assert_eq!((pre.count, col.count), (1, 1));
    }

    #[test]
    fn counting_gives_the_same_result() {
        let words = ["a", "b", "a", "c", "a"];
        let (slow, s1) = measure(|| count_twice(&words));
        let (fast, s2) = measure(|| count_entry(&words));
        assert_eq!(slow.len(), fast.len());
        assert!(fast.iter().all(|(k, v)| slow[*k] == *v));
        assert!(s2.count < s1.count);
    }

    #[test]
    fn hashers_agree() {
        let ids: Vec<u64> = (0..1000).map(|i| i % 77).collect();
        let (a, b) = (sum_std(&ids), sum_fx(&ids));
        assert!(a.len() == b.len() && a.iter().all(|(k, v)| b[k] == *v));
    }

    #[test]
    fn truncate_keeps_the_memory() {
        let scores: Vec<u64> = (0..100_000).collect();
        let hoard = top_ten_hoarding(scores.clone());
        let lean = top_ten(scores);
        assert_eq!(hoard, lean);
        assert_eq!(hoard.capacity(), 100_000); // 800 KB for ten numbers
        assert!(lean.capacity() < 100);
    }
}
