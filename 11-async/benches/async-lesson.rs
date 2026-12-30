use async_lesson::*;
use divan::Bencher;
use std::sync::Arc;

fn main() {
    divan::main();
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread().enable_time().build().unwrap()
}

#[divan::bench_group(sample_count = 20, sample_size = 1)]
mod fifty_prices {
    use super::*;
    #[divan::bench]
    fn one_by_one(b: Bencher) {
        let (rt, db, ids) = (runtime(), Db::default(), (1..=50).collect::<Vec<_>>());
        b.bench_local(|| rt.block_on(total_one_by_one(&db, &ids)));
    }
    #[divan::bench]
    fn ten_at_once(b: Bencher) {
        let (rt, db, ids) = (runtime(), Arc::new(Db::default()), (1..=50).collect::<Vec<_>>());
        b.bench_local(|| rt.block_on(total_concurrent(db.clone(), &ids, 10)));
    }
    #[divan::bench]
    fn batched(b: Bencher) {
        let (rt, db, ids) = (runtime(), Db::default(), (1..=50).collect::<Vec<_>>());
        b.bench_local(|| rt.block_on(total_batched(&db, &ids)));
    }
}
