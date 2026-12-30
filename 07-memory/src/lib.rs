//! Lesson 7: how much memory a design really uses.

/// The obvious choice: 24 bytes per handle, plus one heap block per name.
pub fn strings(names: impl Iterator<Item = String>) -> Vec<String> {
    names.collect()
}

/// No capacity field and no spare room: 16 bytes per handle.
pub fn boxed(names: impl Iterator<Item = String>) -> Vec<Box<str>> {
    names.map(String::into_boxed_str).collect()
}

/// All text in one buffer, plus 4 bytes per name for where it ends.
#[derive(Default)]
pub struct Packed {
    text: String,
    ends: Vec<u32>,
}

impl Packed {
    /// Panics if the text grows beyond 4 GiB.
    pub fn push(&mut self, name: &str) {
        self.text.push_str(name);
        self.ends.push(u32::try_from(self.text.len()).expect("more than 4 GiB of text"));
    }

    pub fn get(&self, i: usize) -> Option<&str> {
        let end = *self.ends.get(i)? as usize;
        let start = if i == 0 { 0 } else { self.ends[i - 1] as usize };
        self.text.get(start..end)
    }

    pub fn len(&self) -> usize {
        self.ends.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }
}

pub fn packed(names: impl Iterator<Item = String>) -> Packed {
    let mut out = Packed::default();
    names.for_each(|n| out.push(&n));
    out.text.shrink_to_fit();
    out.ends.shrink_to_fit();
    out
}

pub fn sample(n: u32) -> impl Iterator<Item = String> {
    (0..n).map(|i| format!("customer-{i:07}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc_count::measure;

    #[test]
    fn same_names_less_memory() {
        const N: u32 = 10_000;
        let (a, s) = measure(|| strings(sample(N)));
        let (b, x) = measure(|| boxed(sample(N)));
        let (c, p) = measure(|| packed(sample(N)));
        for i in 0..N as usize {
            assert_eq!(a[i], *b[i]);
            assert_eq!(Some(&*a[i]), c.get(i));
        }
        assert_eq!((c.len(), c.get(N as usize)), (N as usize, None));
        println!("live bytes: strings {} boxed {} packed {}", s.live, x.live, p.live);
        assert_eq!(p.live, 20 * N as u64); // 16 of text and 4 of index
        assert!(x.live < s.live && p.live < x.live);
    }
}
