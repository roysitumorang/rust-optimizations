//! Lesson 12: tail latency, simulated so that the results are exact.

use std::collections::VecDeque;
use std::time::Duration;

/// Smallest value that at least `p` percent of the samples do not exceed.
pub fn percentile(samples: &mut [Duration], p: f64) -> Option<Duration> {
    assert!((0.0..=100.0).contains(&p));
    if samples.is_empty() {
        return None;
    }
    let rank = (p / 100.0 * samples.len() as f64).ceil() as usize;
    let index = rank.clamp(1, samples.len()) - 1;
    // Linear time on average: no need to sort everything for one value.
    Some(*samples.select_nth_unstable(index).1)
}

pub fn mean(samples: &[Duration]) -> Duration {
    samples.iter().sum::<Duration>() / samples.len().max(1) as u32
}

/// A server that answers in `normal` time but freezes once.
pub struct Server {
    pub normal: Duration,
    pub freeze_at: Duration,
    pub freeze_for: Duration,
}

impl Server {
    fn finish(&self, start: Duration) -> Duration {
        let end = self.freeze_at + self.freeze_for;
        if (self.freeze_at..end).contains(&start) { end + self.normal } else { start + self.normal }
    }
}

/// Waits for each reply before sending the next request.
pub fn closed_loop(s: &Server, interval: Duration, n: u32) -> Vec<Duration> {
    let mut now = Duration::ZERO;
    (0..n)
        .map(|_| {
            let latency = s.finish(now) - now;
            now += latency.max(interval);
            latency
        })
        .collect()
}

/// Sends at fixed times, as independent users do.
pub fn fixed_rate(s: &Server, interval: Duration, n: u32) -> Vec<Duration> {
    (0..n).map(|i| s.finish(interval * i) - interval * i).collect()
}

/// One worker, a request every `interval`, `service` of work for each.
/// With `max_waiting`, requests that find a full queue are rejected at once.
/// Returns the latencies of accepted requests and the number rejected.
pub fn queue(
    interval: Duration,
    service: Duration,
    n: u32,
    max_waiting: Option<usize>,
) -> (Vec<Duration>, u32) {
    let mut ends: VecDeque<Duration> = VecDeque::new(); // requests in the system
    let (mut latencies, mut rejected) = (Vec::new(), 0);
    for i in 0..n {
        let now = interval * i;
        while ends.front().is_some_and(|end| *end <= now) {
            ends.pop_front();
        }
        if max_waiting.is_some_and(|max| ends.len() > max) {
            rejected += 1;
            continue;
        }
        let end = ends.back().copied().unwrap_or(now) + service;
        ends.push_back(end);
        latencies.push(end - now);
    }
    (latencies, rejected)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn the_mean_describes_nobody() {
        let mut v = vec![ms(10); 980];
        v.extend([ms(2000); 20]);
        println!("mean {:?}", mean(&v));
        assert_eq!(percentile(&mut v, 50.0), Some(ms(10)));
        assert_eq!(percentile(&mut v, 99.0), Some(ms(2000)));
        assert_eq!(percentile(&mut v, 0.0), Some(ms(10)));
        assert_eq!(percentile(&mut [], 99.0), None);
    }

    #[test]
    fn coordinated_omission() {
        let s = Server { normal: ms(1), freeze_at: ms(5000), freeze_for: ms(2000) };
        let waiting = percentile(&mut closed_loop(&s, ms(10), 1000), 99.0).unwrap();
        let honest = percentile(&mut fixed_rate(&s, ms(10), 1000), 99.0).unwrap();
        println!("p99: waits for replies {waiting:?}, fixed rate {honest:?}");
        assert_eq!(waiting, ms(1));
        assert!(honest > ms(1800));
    }

    /// 10% more load than the worker can handle.
    #[test]
    fn a_queue_without_a_limit_only_grows() {
        let (interval, service) = (ms(10), ms(11));
        let (mut open, none) = queue(interval, service, 10_000, None);
        let (mut limited, rejected) = queue(interval, service, 10_000, Some(10));
        let (a, b) = (percentile(&mut open, 99.0).unwrap(), percentile(&mut limited, 99.0).unwrap());
        println!("p99: no limit {a:?}, limit {b:?} with {rejected} rejected");
        assert_eq!(none, 0);
        assert!(a > ms(9000));
        assert!(b <= service * 11);
        assert_eq!(limited.len() + rejected as usize, 10_000);
        assert!((800..1000).contains(&rejected));
    }
}
