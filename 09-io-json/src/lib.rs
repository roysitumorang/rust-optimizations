//! Lesson 9: I/O and JSON.

use serde::Deserialize;
use serde::de::{Deserializer as _, Error as _, IgnoredAny, SeqAccess, Visitor};
use std::borrow::Cow;
use std::fmt;
use std::io::{self, BufWriter, Read, Write};

/// One system call for every line when `w` is a file or socket.
pub fn write_unbuffered(mut w: impl Write, rows: u64) -> io::Result<()> {
    for i in 0..rows {
        w.write_all(format!("{i},{}\n", i * 37).as_bytes())?;
    }
    Ok(())
}

/// Collects small writes and passes on large ones.
pub fn write_buffered(w: impl Write, rows: u64) -> io::Result<()> {
    let mut w = BufWriter::new(w);
    for i in 0..rows {
        writeln!(w, "{i},{}", i * 37)?;
    }
    w.flush() // dropping a BufWriter flushes too, but hides the error
}

/// Builds a tree of maps and strings for the whole document.
pub fn total_value(json: &[u8]) -> serde_json::Result<u64> {
    let doc: serde_json::Value = serde_json::from_slice(json)?;
    let orders = doc.as_array().ok_or_else(|| serde_json::Error::custom("expected an array"))?;
    orders.iter().try_fold(0, |sum, o| {
        let amount = o["amount"].as_u64();
        Ok(sum + amount.ok_or_else(|| serde_json::Error::custom("bad amount"))?)
    })
}

#[derive(Deserialize)]
pub struct Order {
    pub id: u64,
    pub customer: String,
    pub amount: u64,
}

/// Reads only known fields, but copies every string.
pub fn total_owned(json: &[u8]) -> serde_json::Result<u64> {
    let orders: Vec<Order> = serde_json::from_slice(json)?;
    Ok(orders.iter().map(|o| o.amount).sum())
}

/// `Cow` borrows from the input, and copies only text that has escapes.
#[derive(Deserialize)]
pub struct OrderRef<'a> {
    pub id: u64,
    #[serde(borrow)]
    pub customer: Cow<'a, str>,
    pub amount: u64,
}

pub fn total_borrowed(json: &[u8]) -> serde_json::Result<u64> {
    let orders: Vec<OrderRef> = serde_json::from_slice(json)?;
    Ok(orders.iter().map(|o| o.amount).sum())
}

/// Holds one element at a time, so memory does not grow with the input.
pub fn total_streamed(r: impl Read) -> serde_json::Result<u64> {
    #[derive(Deserialize)]
    struct Amount {
        amount: u64,
    }
    struct Sum;
    impl<'de> Visitor<'de> for Sum {
        type Value = u64;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("an array of orders")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<u64, A::Error> {
            let mut sum = 0;
            while let Some(order) = seq.next_element::<Amount>()? {
                sum += order.amount;
            }
            Ok(sum)
        }
    }
    // `from_reader` fetches single bytes, so the buffer is essential.
    let mut de = serde_json::Deserializer::from_reader(io::BufReader::new(r));
    let sum = de.deserialize_seq(Sum)?;
    de.end()?; // reject anything after the array
    Ok(sum)
}

/// Checks that a document is valid JSON without keeping any of it.
pub fn is_valid(json: &[u8]) -> bool {
    serde_json::from_slice::<IgnoredAny>(json).is_ok()
}

pub fn sample(n: u64) -> Vec<u8> {
    let rows: Vec<String> = (0..n)
        .map(|i| {
            format!(
                r#"{{"id":{i},"customer":"customer-{i}","amount":{},"note":"leave at the door"}}"#,
                i % 500
            )
        })
        .collect();
    format!("[{}]", rows.join(",")).into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc_count::measure;

    #[derive(Default)]
    struct CountWrites(usize, Vec<u8>);
    impl Write for CountWrites {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0 += 1;
            self.1.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn buffering_saves_system_calls() {
        let (mut a, mut b) = (CountWrites::default(), CountWrites::default());
        write_unbuffered(&mut a, 10_000).unwrap();
        write_buffered(&mut b, 10_000).unwrap();
        assert!(a.1 == b.1);
        println!("writes: {} and {}", a.0, b.0);
        assert_eq!(a.0, 10_000);
        assert!(b.0 < 50);
    }

    #[test]
    fn totals_agree_and_memory_differs() {
        let json = sample(10_000);
        let (a, value) = measure(|| total_value(&json).unwrap());
        let (b, owned) = measure(|| total_owned(&json).unwrap());
        let (c, borrowed) = measure(|| total_borrowed(&json).unwrap());
        let (d, streamed) = measure(|| total_streamed(&json[..]).unwrap());
        assert!(a == b && b == c && c == d);
        println!(
            "input {}\nvalue {value:?}\nowned {owned:?}\nborrowed {borrowed:?}\nstreamed {streamed:?}",
            json.len()
        );
        assert!(borrowed.count < 50 && owned.count > 10_000);
        assert!(streamed.peak < 20_000);
    }

    #[test]
    fn broken_input_is_an_error_everywhere() {
        for bad in [
            "",
            "{}",
            "[{\"id\":1,\"customer\":\"a\",\"amount\":5}",
            "[] x",
            "[{\"id\":1,\"customer\":\"a\",\"amount\":-5}]",
        ] {
            let j = bad.as_bytes();
            assert!(total_value(j).is_err(), "{bad}");
            assert!(total_owned(j).is_err(), "{bad}");
            assert!(total_borrowed(j).is_err(), "{bad}");
            assert!(total_streamed(j).is_err(), "{bad}");
        }
        assert!(is_valid(b"[]") && !is_valid(b"["));
    }

    /// `&str` fields work in every test until a customer types a quote.
    #[test]
    fn plain_str_fails_on_escapes() {
        #[derive(Deserialize)]
        struct Fragile<'a> {
            #[allow(dead_code)]
            customer: &'a str,
        }
        let escaped = r#"{"id":1,"customer":"The \"Best\" Shop","amount":5}"#;
        assert!(serde_json::from_str::<Fragile>(escaped).is_err());
        let ok: OrderRef = serde_json::from_str(escaped).unwrap();
        assert!(matches!(ok.customer, Cow::Owned(_)));
        assert_eq!(ok.customer, "The \"Best\" Shop");
    }
}
