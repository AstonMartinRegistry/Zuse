//! v3 diagnostic: the frozen `thread_churn_hundreds_bounded` body (tests/common/extra.rs) with zalloc stats
//! printed after every round. usage: zv3_rss [ROUNDS=4]
use std::thread;
use zalloc::prng::Rng;

#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

fn one_round(seed: u64) {
    let mut left: Vec<Vec<Box<[u8]>>> = Vec::new();
    for b in 0..25u64 {
        let hs: Vec<_> = (0..8u64)
            .map(|t| {
                thread::spawn(move || {
                    let mut rng = Rng::new(seed * 1000 + b * 10 + t);
                    let mut keep = Vec::new();
                    let mut tmp = Vec::new();
                    for i in 0..3000usize {
                        let n = 1 + rng.below(20_000) as usize % if i % 7 == 0 { 20_000 } else { 600 };
                        let v = vec![(i % 251) as u8; n].into_boxed_slice();
                        if i % 64 == 0 { keep.push(v) } else if i % 3 == 0 { tmp.push(v) }
                        if tmp.len() > 200 { tmp.clear() }
                    }
                    keep
                })
            })
            .collect();
        for h in hs {
            left.push(h.join().unwrap());
        }
    }
    for k in left {
        for b in k {
            assert!(b.iter().all(|&x| x == b[0]));
        }
    }
}

fn main() {
    let rounds: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(4);
    let mut first = 0;
    for r in 1..=rounds {
        one_round(r);
        let rss = zalloc::workloads::rss_kb();
        if r == 1 { first = rss; }
        let s = zalloc::stats();
        println!(
            "round {r}: rss {} KiB (+{} MiB) mapped {} unmapped {} reused {} live {} abandoned {} spares {} limit {}",
            rss, (rss as i64 - first as i64) / 1024, s.segments_mapped, s.segments_unmapped, s.segments_reused,
            s.segments_mapped - s.segments_unmapped - s.segments_spare_now, s.segments_abandoned_now,
            s.segments_spare_now, s.spare_limit
        );
    }
}
