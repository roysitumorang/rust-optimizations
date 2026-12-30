//! Lesson 11: async services with Tokio.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::sleep;

/// A pretend database with a 1 ms round trip.
#[derive(Default)]
pub struct Db {
    pub round_trips: AtomicU64,
}

impl Db {
    pub async fn price(&self, id: u64) -> u64 {
        self.prices(&[id]).await[0]
    }

    /// `SELECT ... WHERE id = ANY($1)`
    pub async fn prices(&self, ids: &[u64]) -> Vec<u64> {
        self.round_trips.fetch_add(1, Ordering::Relaxed);
        sleep(Duration::from_millis(1)).await;
        ids.iter().map(|id| id * 10).collect()
    }
}

/// The N+1 problem. `async` does not make this concurrent.
pub async fn total_one_by_one(db: &Db, ids: &[u64]) -> u64 {
    let mut total = 0;
    for id in ids {
        total += db.price(*id).await;
    }
    total
}

/// At most `limit` queries at once. Still one round trip per id.
pub async fn total_concurrent(db: Arc<Db>, ids: &[u64], limit: usize) -> u64 {
    let permits = Arc::new(Semaphore::new(limit));
    let mut tasks = JoinSet::new(); // dropping it cancels its tasks
    for &id in ids {
        // Waiting here, before spawning, also limits the number of tasks.
        let permit = permits.clone().acquire_owned().await.expect("never closed");
        let db = db.clone();
        tasks.spawn(async move {
            let price = db.price(id).await;
            drop(permit);
            price
        });
    }
    tasks.join_all().await.into_iter().sum()
}

/// One round trip for everything.
pub async fn total_batched(db: &Db, ids: &[u64]) -> u64 {
    db.prices(ids).await.into_iter().sum()
}

/// Blocks a runtime thread: every other task on that thread stops too.
pub async fn hash_blocking(work: Duration) {
    std::thread::sleep(work); // stands in for bcrypt, compression, file I/O
}

/// Moves the work to a thread that is allowed to block.
pub async fn hash_offloaded(work: Duration) {
    tokio::task::spawn_blocking(move || std::thread::sleep(work)).await.expect("worker panicked");
}

#[derive(Default)]
pub struct Accounts {
    pub from: AtomicU64,
    pub to: AtomicU64,
}

/// Dropping this future at its `.await` loses the money: a timeout or a closed
/// connection is enough.
pub async fn transfer(a: Arc<Accounts>, amount: u64) {
    a.from.fetch_sub(amount, Ordering::SeqCst);
    sleep(Duration::from_millis(50)).await;
    a.to.fetch_add(amount, Ordering::SeqCst);
}

/// A spawned task keeps running when its caller goes away.
pub async fn transfer_safe(a: Arc<Accounts>, amount: u64) {
    tokio::spawn(transfer(a, amount)).await.expect("transfer panicked");
}

/// A local variable that lives across an `.await` is stored in the future.
pub async fn large_future() -> usize {
    let buf = [0u8; 16 * 1024];
    sleep(Duration::from_millis(1)).await;
    buf.len()
}

pub async fn small_future() -> usize {
    let buf = vec![0u8; 16 * 1024];
    sleep(Duration::from_millis(1)).await;
    buf.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{Instant, timeout};

    // `start_paused` uses a virtual clock: exact results, no waiting.
    #[tokio::test(start_paused = true)]
    async fn fewer_round_trips_win() {
        let ids: Vec<u64> = (1..=50).collect();
        let want = 12_750;

        let db = Arc::new(Db::default());
        let start = Instant::now();
        assert_eq!(total_one_by_one(&db, &ids).await, want);
        let one_by_one = (start.elapsed().as_millis(), db.round_trips.load(Ordering::Relaxed));

        let db = Arc::new(Db::default());
        let start = Instant::now();
        assert_eq!(total_concurrent(db.clone(), &ids, 10).await, want);
        let concurrent = (start.elapsed().as_millis(), db.round_trips.load(Ordering::Relaxed));

        let db = Arc::new(Db::default());
        let start = Instant::now();
        assert_eq!(total_batched(&db, &ids).await, want);
        let batched = (start.elapsed().as_millis(), db.round_trips.load(Ordering::Relaxed));

        println!("(ms, round trips): {one_by_one:?} {concurrent:?} {batched:?}");
        assert!(one_by_one.0 >= 50 && one_by_one.1 == 50);
        assert!(concurrent.0 < 20 && concurrent.1 == 50);
        assert!(batched.0 < 5 && batched.1 == 1);
    }

    /// Longest pause seen by a task that wants to run every 5 ms.
    async fn longest_pause(job: impl Future<Output = ()>) -> Duration {
        let heartbeat = async {
            let (mut longest, mut last) = (Duration::ZERO, Instant::now());
            for _ in 0..60 {
                sleep(Duration::from_millis(5)).await;
                longest = longest.max(last.elapsed());
                last = Instant::now();
            }
            longest
        };
        tokio::join!(heartbeat, job).0
    }

    #[tokio::test]
    async fn blocking_freezes_other_tasks() {
        let work = Duration::from_millis(200);
        let blocked = longest_pause(hash_blocking(work)).await;
        let offloaded = longest_pause(hash_offloaded(work)).await;
        println!("longest pause: blocking {blocked:?}, offloaded {offloaded:?}");
        assert!(blocked >= work);
        assert!(offloaded < blocked);
    }

    #[tokio::test(start_paused = true)]
    async fn a_timeout_can_stop_work_halfway() {
        let new = || Arc::new(Accounts { from: AtomicU64::new(100), to: AtomicU64::new(0) });
        let balance = |a: &Accounts| (a.from.load(Ordering::SeqCst), a.to.load(Ordering::SeqCst));

        let a = new();
        assert!(timeout(Duration::from_millis(10), transfer(a.clone(), 30)).await.is_err());
        sleep(Duration::from_secs(1)).await;
        assert_eq!(balance(&a), (70, 0)); // 30 has vanished

        let a = new();
        assert!(timeout(Duration::from_millis(10), transfer_safe(a.clone(), 30)).await.is_err());
        sleep(Duration::from_secs(1)).await;
        assert_eq!(balance(&a), (70, 30));
    }

    #[tokio::test(start_paused = true)]
    async fn buffers_make_futures_large() {
        let (large, small) = (size_of_val(&large_future()), size_of_val(&small_future()));
        println!("future sizes: {large} and {small} bytes");
        assert!(large > 16 * 1024 && small < 512);
        assert_eq!(large_future().await, small_future().await);
    }
}
