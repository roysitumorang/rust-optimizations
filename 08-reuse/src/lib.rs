//! Lesson 8: reusing memory.

use std::fmt::Write;
use std::io::{self, BufRead};
use std::ops::{Deref, DerefMut};
use std::sync::{Mutex, PoisonError};

/// `lines()` returns a new `String` for every line.
pub fn longest_lines(r: impl BufRead) -> io::Result<usize> {
    let mut longest = 0;
    for line in r.lines() {
        longest = longest.max(line?.len());
    }
    Ok(longest)
}

/// One buffer for all lines.
pub fn longest_reused(mut r: impl BufRead) -> io::Result<usize> {
    let (mut line, mut longest) = (String::new(), 0);
    loop {
        line.clear(); // `read_line` appends
        if r.read_line(&mut line)? == 0 {
            return Ok(longest);
        }
        let text = line.strip_suffix('\n').unwrap_or(&line);
        longest = longest.max(text.strip_suffix('\r').unwrap_or(text).len());
    }
}

/// The simplest reuse: the caller owns the buffer.
pub fn render(buf: &mut String, rows: &[(u64, u64)]) {
    for (id, amount) in rows {
        writeln!(buf, "{id},{amount}").expect("writing to a String cannot fail");
    }
}

/// Lends out cleared buffers.
///
/// A returned buffer cannot be used by accident, because the borrow checker
/// refuses to compile it:
///
/// ```compile_fail,E0505
/// let pool = reuse::Pool::new(4, 1024);
/// let mut buf = pool.get();
/// buf.push_str("secret");
/// let text: &str = &buf;
/// drop(buf);              // back to the pool
/// println!("{text}");     // error: borrowed value was moved
/// ```
pub struct Pool {
    free: Mutex<Vec<String>>,
    max_buffers: usize,
    max_capacity: usize,
}

impl Pool {
    pub fn new(max_buffers: usize, max_capacity: usize) -> Self {
        Self { free: Mutex::new(Vec::with_capacity(max_buffers)), max_buffers, max_capacity }
    }

    pub fn get(&self) -> Pooled<'_> {
        let buf = self.lock().pop().unwrap_or_default();
        Pooled { pool: self, buf }
    }

    pub fn idle(&self) -> usize {
        self.lock().len()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<String>> {
        // A panic elsewhere cannot leave this list half updated.
        self.free.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Pooled<'a> {
    pool: &'a Pool,
    buf: String,
}

impl Deref for Pooled<'_> {
    type Target = String;
    fn deref(&self) -> &String {
        &self.buf
    }
}

impl DerefMut for Pooled<'_> {
    fn deref_mut(&mut self) -> &mut String {
        &mut self.buf
    }
}

impl Drop for Pooled<'_> {
    fn drop(&mut self) {
        let mut buf = std::mem::take(&mut self.buf);
        if buf.capacity() > self.pool.max_capacity {
            return; // do not keep giants
        }
        buf.clear();
        let mut free = self.pool.lock();
        if free.len() < self.pool.max_buffers {
            free.push(buf);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc_count::measure;

    #[test]
    fn one_buffer_for_all_lines() {
        let text = "short\na longer line\r\n\nend".repeat(500);
        let (a, slow) = measure(|| longest_lines(text.as_bytes()).unwrap());
        let (b, fast) = measure(|| longest_reused(text.as_bytes()).unwrap());
        assert_eq!(a, b);
        println!("lines {slow:?}\nreused {fast:?}");
        assert!(slow.count > 1000 && fast.count < 5);
    }

    #[test]
    fn pool_reuses_and_clears() {
        let pool = Pool::new(2, 1024);
        pool.get().push_str("previous customer");
        let (len, s) = measure(|| {
            let mut buf = pool.get();
            buf.push('x');
            buf.len()
        });
        assert_eq!((len, s.count), (1, 0));
    }

    #[test]
    fn pool_is_limited() {
        let pool = Pool::new(2, 1024);
        pool.get().push_str(&"x".repeat(5000));
        assert_eq!(pool.idle(), 0); // too large to keep
        drop([pool.get(), pool.get(), pool.get()]);
        assert_eq!(pool.idle(), 2);
    }
}
