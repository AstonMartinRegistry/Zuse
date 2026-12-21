#![forbid(unsafe_code)]
use std::{
    fs::File,
    io::Read,
    sync::{Barrier, Mutex},
    thread,
    time::{Duration, Instant},
};

#[cfg(feature = "za")]
#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;
#[cfg(feature = "mi")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
#[cfg(not(any(feature = "za", feature = "mi")))]
#[global_allocator]
static GLOBAL: std::alloc::System = std::alloc::System;

const REQUESTS: usize = 40960;
const SIZES: [usize; 8] = [1024, 2048, 4096, 8192, 12288, 16384, 8192, 12288];
fn field(file: &str, tag: &str) -> usize {
    let mut storage = [0u8; 8192];
    let n = File::open(file).unwrap().read(&mut storage).unwrap();
    let report = std::str::from_utf8(&storage[..n]).unwrap();
    report
        .lines()
        .find(|s| s.starts_with(tag))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}
fn rss() -> usize {
    field("/proc/self/smaps_rollup", "Rss:")
}
fn peak() -> usize {
    field("/proc/self/status", "VmHWM:")
}
fn length(id: usize, s: usize) -> usize {
    SIZES[((id * 5 + s) ^ (id / 8)) & 7]
}
fn pattern(id: usize, s: usize) -> u8 {
    (1 + ((id * 127 + s) % 255)) as u8
}
fn target(id: usize, s: usize) -> u64 {
    (id as u64 + 1) * (length(id, s) as u64 + 1) * pattern(id, s) as u64
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let w = args[1].parse::<usize>().unwrap();
    let depth = args[2].parse::<usize>().unwrap();
    let seed = args[3].parse::<usize>().unwrap();
    let batch = w * depth;
    assert_eq!(REQUESTS % batch, 0);
    assert_eq!(depth % 8, 0);
    assert!(w >= 2);
    let rounds = REQUESTS / batch;
    let bytes = SIZES.iter().sum::<usize>() * batch / 8;
    let total = REQUESTS / 8 * SIZES.iter().sum::<usize>();
    let cadence = Duration::from_nanos(5500 * batch as u64);
    let baseline = rss();
    let mut res = [0u128; 16];
    let expected = (0..REQUESTS).map(|i| target(i, seed)).sum::<u64>();
    let queues: Vec<Mutex<Vec<Vec<u8>>>> = (0..w)
        .map(|_| Mutex::new(Vec::with_capacity(depth)))
        .collect();
    let ready = Barrier::new(w + 1);
    let start = Barrier::new(w + 1);
    let filled = Barrier::new(w + 1);
    let drain = Barrier::new(w + 1);
    let done = Barrier::new(w + 1);
    let exit = Barrier::new(w + 1);
    let stats = thread::scope(|scope| {
        let mut joins = Vec::new();
        for me in 0..w {
            let queues = &queues;
            let (ready, start, filled, drain, done, exit) =
                (&ready, &start, &filled, &drain, &done, &exit);
            joins.push(scope.spawn(move || {
                let mut sum = 0u64;
                ready.wait();
                for r in 0..=rounds {
                    let offset = r.saturating_sub(1) * batch;
                    start.wait();
                    {
                        let mut q = queues[(me + 1) % w].lock().unwrap();
                        assert!(q.is_empty());
                        for i in 0..depth {
                            let id = offset + me * depth + i;
                            q.push(vec![pattern(id, seed); length(id, seed)]);
                        }
                    }
                    filled.wait();
                    drain.wait();
                    {
                        let mut q = queues[me].lock().unwrap();
                        assert_eq!(q.len(), depth);
                        for (i, v) in q.drain(..).enumerate() {
                            let id = offset + ((me + w - 1) % w) * depth + i;
                            assert_eq!(v.len(), length(id, seed));
                            assert_eq!(v.capacity(), v.len());
                            let byte = pattern(id, seed);
                            assert!(v.iter().all(|&x| x == byte));
                            if r > 0 {
                                sum += (id as u64 + 1) * (v.len() as u64 + 1) * (v[0] as u64);
                            }
                        }
                    }
                    done.wait();
                }
                exit.wait();
                sum
            }));
        }
        ready.wait();
        res[0] = rss() as u128;
        // Warmup. All requests are simultaneously resident before consumption.
        start.wait();
        filled.wait();
        assert_eq!(
            queues
                .iter()
                .map(|q| q.lock().unwrap().iter().map(Vec::len).sum::<usize>())
                .sum::<usize>(),
            bytes
        );
        res[1] = rss() as u128;
        drain.wait();
        done.wait();
        let mut active = 0u128;
        let mut late = 0;
        let epoch = Instant::now();
        for i in 0..rounds {
            let deadline = epoch + cadence * i as u32;
            if let Some(d) = deadline.checked_duration_since(Instant::now()) {
                thread::sleep(d)
            }
            let begin = Instant::now();
            start.wait();
            filled.wait();
            drain.wait();
            done.wait();
            active += begin.elapsed().as_nanos();
            if Instant::now() > deadline + cadence {
                late += 1;
            }
        }
        let elapsed = epoch.elapsed().as_nanos();
        res[2] = rss() as u128;
        res[3] = peak() as u128;
        thread::sleep(Duration::from_millis(125));
        res[4] = rss() as u128;
        exit.wait();
        let got = joins.into_iter().map(|h| h.join().unwrap()).sum::<u64>();
        assert_eq!(got, expected);
        (got, active, elapsed, late)
    });
    let after = rss();
    assert!(queues.iter().all(|q| q.lock().unwrap().is_empty()));
    let (got, active, elapsed, late) = stats;
    println!(
        "{w},{depth},{seed},{rounds},{bytes},{total},{got},{active},{elapsed},{late},{baseline},{},{},{},{},{},{after}",
        res[0], res[1], res[2], res[3], res[4]
    );
}
