//! Lesson 4: strings and bytes.

use std::borrow::Cow;
use std::fmt::Write;

/// Copies everything written so far for every part.
pub fn join_format(parts: &[&str]) -> String {
    let mut out = String::new();
    for p in parts {
        out = format!("{out}{p},");
    }
    out
}

/// Appends to one buffer of the right size.
pub fn join_push(parts: &[&str]) -> String {
    let mut out = String::with_capacity(parts.iter().map(|p| p.len() + 1).sum());
    for p in parts {
        out.push_str(p);
        out.push(',');
    }
    out
}

/// Allocates a new key on every call.
pub fn key(id: u64) -> String {
    format!("user:{id}")
}

/// Writes the key into a buffer that the caller reuses.
pub fn key_into(buf: &mut String, id: u64) {
    buf.clear();
    write!(buf, "user:{id}").expect("writing to a String cannot fail");
}

/// Always allocates, even when nothing changes.
pub fn normalize_always(email: &str) -> String {
    email.trim().to_ascii_lowercase()
}

/// Allocates only when the text really changes.
pub fn normalize(email: &str) -> Cow<'_, str> {
    let email = email.trim();
    if email.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(email.to_ascii_lowercase())
    } else {
        Cow::Borrowed(email)
    }
}

/// Builds a vector of all fields to use one of them.
pub fn status_collect(line: &str) -> Option<&str> {
    let fields: Vec<&str> = line.split(',').collect();
    fields.get(2).copied()
}

/// Stops at the field it needs and allocates nothing.
pub fn status(line: &str) -> Option<&str> {
    line.split(',').nth(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc_count::measure;

    #[test]
    fn join_agrees_and_allocates_once() {
        let parts = vec!["order"; 1000];
        let (a, slow) = measure(|| join_format(&parts));
        let (b, fast) = measure(|| join_push(&parts));
        assert_eq!(a, b);
        println!("format {slow:?}\npush {fast:?}");
        assert!(slow.count >= 1000);
        assert_eq!(fast.count, 1);
    }

    #[test]
    fn reused_key_buffer_does_not_allocate() {
        let mut buf = String::with_capacity(32);
        let ((), s) = measure(|| (0..1000).for_each(|id| key_into(&mut buf, id)));
        assert_eq!(s.count, 0);
        assert_eq!(buf, key(999));
    }

    #[test]
    fn cow_allocates_only_for_changes() {
        for (input, allocs) in [(" roy@example.com ", 0), ("Roy@Example.com", 1)] {
            let (out, s) = measure(|| normalize(input));
            assert_eq!(out, normalize_always(input));
            assert_eq!(s.count, allocs, "{input}");
        }
    }

    #[test]
    fn one_field_without_a_vector() {
        for line in ["1,a,PAID,9", "1,a", "", ",,"] {
            let (out, s) = measure(|| status(line));
            assert_eq!(out, status_collect(line));
            assert_eq!(s.count, 0);
        }
    }

    /// `len` counts bytes, and slicing inside a character panics.
    #[test]
    fn text_is_utf8() {
        let s = "naïve";
        assert_eq!((s.len(), s.chars().count()), (6, 5));
        assert_eq!(s.get(0..3), None);
    }
}
