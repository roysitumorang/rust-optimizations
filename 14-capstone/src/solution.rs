//! One possible answer to the capstone. Try yours first.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::io::{self, BufRead};

/// Same behaviour as [`crate::report`]. Memory use depends on the number of
/// shops and the longest line, not on the size of the input.
pub fn report(mut r: impl BufRead) -> io::Result<String> {
    // A BTreeMap keeps the shops sorted, which the output needs anyway.
    let mut totals: BTreeMap<Box<str>, u128> = BTreeMap::new();
    let mut line = Vec::new();
    loop {
        line.clear();
        if r.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if let Some((shop, amount)) = parse(line.trim_ascii()) {
            // `entry` would need an owned key for every line.
            match totals.get_mut(shop) {
                Some(total) => *total += u128::from(amount),
                None => {
                    totals.insert(shop.into(), u128::from(amount));
                }
            }
        }
    }

    let mut out = String::new();
    for (shop, total) in &totals {
        writeln!(out, "{shop}: {total}").expect("writing to a String cannot fail");
    }
    Ok(out)
}

fn parse(line: &[u8]) -> Option<(&str, u64)> {
    let mut fields = line.split(|b| *b == b',');
    let (date, shop) = (fields.next()?, fields.next()?);
    let (status, amount) = (fields.next()?, fields.next()?);
    let valid = fields.next().is_none()
        && status == b"PAID"
        && !date.is_empty()
        && date.iter().all(|b| b.is_ascii_digit() || *b == b'-')
        && !shop.is_empty()
        && shop.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'z' | b'-'));
    if !valid {
        return None;
    }
    Some((std::str::from_utf8(shop).ok()?, parse_amount(amount)?))
}

/// `str::parse` would also accept a leading plus sign.
fn parse_amount(digits: &[u8]) -> Option<u64> {
    if digits.is_empty() {
        return None;
    }
    digits.iter().try_fold(0u64, |n, b| {
        let digit = b.is_ascii_digit().then(|| u64::from(b - b'0'))?;
        n.checked_mul(10)?.checked_add(digit)
    })
}
