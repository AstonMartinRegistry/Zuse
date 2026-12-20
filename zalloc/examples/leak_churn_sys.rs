//! Review repro: long-lived threads that spawn short threads, keep the blocks those return, and free them
//! later. Prints zalloc's segment counters and RSS once a second. Usage: leak_churn [churners] [secs] [sizes]
//! sizes: "mixed" (64..6064 B, ~45 classes) or "one" (all 1000 B).
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::time::{Duration, Instant};

#[global_allocator]
static GLOBAL: std::alloc::System = std::alloc::System;

static STOP: AtomicBool = AtomicBool::new(false);
static SPAWNS: AtomicU64 = AtomicU64::new(0);

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let churners: usize = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(6);
    let secs: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
    let mixed = a.get(3).map(|s| s != "one").unwrap_or(true);
    let hs: Vec<_> = (0..churners)
        .map(|t| {
            std::thread::spawn(move || {
                let mut keep: Vec<Box<[u8]>> = Vec::new();
                while !STOP.load(Relaxed) {
                    let v: Vec<Box<[u8]>> = std::thread::spawn(move || {
                        (0..200)
                            .map(|k| vec![k as u8; if mixed { 64 + (k * 37 + t) % 6000 } else { 1000 }].into_boxed_slice())
                            .collect()
                    })
                    .join()
                    .unwrap();
                    SPAWNS.fetch_add(1, Relaxed);
                    keep.extend(v);
                    if keep.len() > 4000 {
                        keep.drain(..2000);
                    }
                }
            })
        })
        .collect();
    let t0 = Instant::now();
    let mut peak = 0;
    while t0.elapsed() < Duration::from_secs(secs) {
        std::thread::sleep(Duration::from_secs(1));
        let s = zalloc::Stats::default();
        let rss = zalloc::workloads::rss_kb();
        peak = peak.max(rss);
        println!(
            "t={:>3}s spawns={} mapped={} unmapped={} reused={} abandoned_now={} spare={}/{} live={} rss_mb={}",
            t0.elapsed().as_secs(),
            SPAWNS.load(Relaxed),
            s.segments_mapped,
            s.segments_unmapped,
            s.segments_reused,
            s.segments_abandoned_now,
            s.segments_spare_now,
            s.spare_limit,
            s.segments_mapped - s.segments_unmapped - s.segments_spare_now,
            rss / 1024
        );
        if rss > 6 << 20 {
            println!("RSS over 6 GiB: stopping");
            break;
        }
    }
    STOP.store(true, Relaxed);
    for h in hs {
        h.join().unwrap();
    }
    println!("ZQ_RESULT: churn repro: {} short threads, peak RSS {} MiB (live data ~ {} MiB)", SPAWNS.load(Relaxed), peak / 1024, churners * 4000 * if mixed { 3 } else { 1 } / 1024);
}
