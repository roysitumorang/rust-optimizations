//! Lesson 14. `report` is correct but wasteful.
//! Make it fast without changing its output. The tests tell you if it breaks.

#![allow(clippy::all)] // Clippy knows some of the answers. Delete this line when you need a hint.

pub mod solution;

use regex::Regex;
use std::io::{self, BufRead};

#[derive(Clone)]
struct Sale {
    shop: String,
    amount: u64,
}

/// Reads "date,shop,status,amount" lines and returns the total of the PAID
/// lines for each shop, sorted by shop name. Invalid lines are skipped.
pub fn report(mut r: impl BufRead) -> io::Result<String> {
    let mut data = Vec::new();
    r.read_to_end(&mut data)?;
    let text = String::from_utf8_lossy(&data).to_string();
    let lines: Vec<String> = text.split('\n').map(|l| l.to_string()).collect();

    let mut sales: Vec<Box<Sale>> = Vec::new();
    for line in lines.clone() {
        let line = line.trim_matches(|c: char| c.is_ascii_whitespace()).to_string();
        let valid = Regex::new("^[0-9-]+,[a-z0-9-]+,[A-Z]+,[0-9]+$").unwrap();
        if !valid.is_match(&line) {
            continue;
        }
        let fields: Vec<String> = line.split(',').map(|f| f.to_string()).collect();
        if fields[2].to_lowercase() != "paid" {
            continue;
        }
        let Ok(amount) = fields[3].parse::<u64>() else { continue };
        sales.push(Box::new(Sale { shop: fields[1].clone(), amount }));
    }

    let mut shops: Vec<String> = Vec::new();
    for s in sales.clone() {
        if !shops.contains(&s.shop) {
            shops.push(s.shop.clone());
        }
    }
    shops.sort();

    let mut out = String::new();
    for shop in shops.clone() {
        let mut total: u128 = 0;
        for s in sales.clone() {
            if s.shop == shop {
                total += u128::from(s.amount);
            }
        }
        out = format!("{out}{shop}: {total}\n");
    }
    Ok(out)
}

/// Input for tests and benchmarks: `n` lines for up to 100 shops.
pub fn sample(n: u64) -> String {
    let status = ["PAID", "PAID", "PENDING", "CANCELLED"];
    (0..n)
        .map(|i| {
            let shop = i.wrapping_mul(2_654_435_761) % 100;
            format!("2026-12-30,shop-{shop},{},{}\n", status[(i % 4) as usize], i % 900 + 100)
        })
        .collect()
}
