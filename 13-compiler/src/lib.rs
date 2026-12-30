//! Lesson 13: helping the compiler, and checking whether it needed help.

/// Every access is checked, because `b` could be shorter than `a`.
pub fn add_indexed(a: &mut [u32], b: &[u32]) {
    for i in 0..a.len() {
        a[i] = a[i].wrapping_add(b[i]);
    }
}

/// `zip` stops at the shorter slice, so no check is needed.
pub fn add_zip(a: &mut [u32], b: &[u32]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter_mut().zip(b) {
        *x = x.wrapping_add(*y);
    }
}

/// Floating point additions must happen in the written order, one by one.
pub fn sum_f32(v: &[f32]) -> f32 {
    v.iter().sum()
}

/// Eight independent sums, which fit the CPU's vector instructions.
/// The result can differ in the last digits.
pub fn sum_f32_lanes(v: &[f32]) -> f32 {
    let (chunks, rest) = v.as_chunks::<8>();
    let mut lanes = [0.0f32; 8];
    for c in chunks {
        for (l, x) in lanes.iter_mut().zip(c) {
            *l += x;
        }
    }
    lanes.iter().sum::<f32>() + rest.iter().sum::<f32>()
}

pub trait Discount {
    fn apply(&self, price: u64) -> u64;
}
pub struct Percent(pub u64);
pub struct Fixed(pub u64);

impl Discount for Percent {
    fn apply(&self, price: u64) -> u64 {
        price - price * self.0 / 100
    }
}
impl Discount for Fixed {
    fn apply(&self, price: u64) -> u64 {
        price.saturating_sub(self.0)
    }
}

/// One copy of the code; each call goes through a pointer.
pub fn total_dyn(prices: &[u64], d: &dyn Discount) -> u64 {
    prices.iter().map(|p| d.apply(*p)).sum()
}

/// One copy of the code per type; calls can be inlined.
pub fn total_generic<D: Discount>(prices: &[u64], d: &D) -> u64 {
    prices.iter().map(|p| d.apply(*p)).sum()
}

/// An overflow panics in debug builds and silently wraps in release builds.
/// For money, ask for the behaviour you want.
pub fn add_money(balance: u64, amount: u64) -> Option<u64> {
    balance.checked_add(amount)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_agree() {
        let b: Vec<u32> = (0..1001).collect();
        let (mut x, mut y) = (b.clone(), b.clone());
        add_indexed(&mut x, &b);
        add_zip(&mut y, &b);
        assert_eq!(x, y);
    }

    #[test]
    fn float_sums_are_close() {
        for n in [0u16, 1, 7, 8, 1003] {
            let v: Vec<f32> = (0..n).map(|i| f32::from(i) * 0.1).collect();
            let (a, b) = (sum_f32(&v), sum_f32_lanes(&v));
            assert!((a - b).abs() <= a.abs() * 1e-4, "{a} {b}");
        }
    }

    #[test]
    fn dispatch_agrees() {
        let prices: Vec<u64> = (0..1000).collect();
        assert_eq!(total_dyn(&prices, &Percent(10)), total_generic(&prices, &Percent(10)));
        assert_eq!(total_dyn(&prices, &Fixed(7)), total_generic(&prices, &Fixed(7)));
    }

    #[test]
    fn overflow_is_reported() {
        assert_eq!(add_money(1, 2), Some(3));
        assert_eq!(add_money(u64::MAX, 1), None);
    }
}
