//! Lesson 5: ownership, clones and boxes.

use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub customer: String,
    pub items: Vec<u64>,
}

pub fn orders(n: u64) -> Vec<Order> {
    (0..n).map(|i| Order { customer: format!("customer-{i}"), items: vec![i, i + 1, i + 2] }).collect()
}

/// Taking `Vec<Order>` forces callers that still need the data to clone it.
pub fn total_owned(orders: Vec<Order>) -> u64 {
    orders.iter().flat_map(|o| &o.items).sum()
}

/// Reading needs only a borrow.
pub fn total(orders: &[Order]) -> u64 {
    orders.iter().flat_map(|o| &o.items).sum()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: u64,
    pub price: u64,
    pub rest: [u64; 6],
}

fn item(id: u64) -> Item {
    Item { id, price: id % 100, rest: [id; 6] }
}

/// One allocation, items next to each other.
pub fn values(n: u64) -> Vec<Item> {
    (0..n).map(item).collect()
}

/// One allocation per item, plus a pointer to follow for each.
#[allow(clippy::vec_box)] // the point of the lesson
pub fn boxes(n: u64) -> Vec<Box<Item>> {
    (0..n).map(|i| Box::new(item(i))).collect()
}

/// Every subscriber gets a full copy of the message.
pub fn broadcast_clone(message: &str, subscribers: usize) -> Vec<String> {
    vec![message.to_string(); subscribers]
}

/// Every subscriber shares one copy; cloning an `Arc` only adds to a counter.
pub fn broadcast_arc(message: &str, subscribers: usize) -> Vec<Arc<str>> {
    vec![Arc::from(message); subscribers]
}

#[derive(Default)]
pub struct Batch {
    pending: Vec<Order>,
}

impl Batch {
    pub fn push(&mut self, order: Order) {
        self.pending.push(order);
    }

    /// Copies everything, only to throw the original away.
    pub fn flush_clone(&mut self) -> Vec<Order> {
        let out = self.pending.clone();
        self.pending.clear();
        out
    }

    /// Moves the vector out and leaves an empty one behind.
    pub fn flush(&mut self) -> Vec<Order> {
        std::mem::take(&mut self.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc_count::measure;

    #[test]
    fn borrowing_costs_nothing() {
        let data = orders(1000);
        let (a, cloned) = measure(|| total_owned(data.clone()));
        let (b, borrowed) = measure(|| total(&data));
        assert_eq!(a, b);
        println!("clone {cloned:?}");
        assert_eq!(cloned.count, 2001);
        assert_eq!(borrowed.count, 0);
    }

    #[test]
    fn boxes_allocate_per_item() {
        let (v, sv) = measure(|| values(1000));
        let (b, sb) = measure(|| boxes(1000));
        assert!(v.iter().zip(&b).all(|(x, y)| *x == **y));
        assert_eq!((sv.count, sb.count), (1, 1001));
    }

    #[test]
    fn arc_shares_one_copy() {
        let msg = "x".repeat(10_000);
        let (_a, clones) = measure(|| broadcast_clone(&msg, 100));
        let (_b, shared) = measure(|| broadcast_arc(&msg, 100));
        println!("clone {clones:?}\narc {shared:?}");
        assert!(clones.live > 1_000_000);
        assert!(shared.live < 12_000);
    }

    #[test]
    fn take_moves_instead_of_copying() {
        let fill = || {
            let mut b = Batch::default();
            orders(100).into_iter().for_each(|o| b.push(o));
            b
        };
        let (mut slow, mut fast) = (fill(), fill());
        let (a, sa) = measure(|| slow.flush_clone());
        let (b, sb) = measure(|| fast.flush());
        assert_eq!(a, b);
        assert!(slow.flush().is_empty() && fast.flush().is_empty());
        assert_eq!((sa.count, sb.count), (201, 0));
    }
}
