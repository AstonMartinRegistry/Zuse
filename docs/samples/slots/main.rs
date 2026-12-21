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

const W: usize = 4;
const REQUESTS: usize = 40960;
const SIZES: [usize; 8] = [1024, 2048, 4096, 8192, 12288, 16384, 8192, 12288];

fn field(file: &str, tag: &str, column: usize) -> u64 {
    let mut data = [0u8; 8192];
    let n = File::open(file).unwrap().read(&mut data).unwrap();
    let line = std::str::from_utf8(&data[..n])
        .unwrap()
        .lines()
        .find(|s| s.starts_with(tag))
        .unwrap();
    line.split_whitespace()
        .nth(column)
        .unwrap()
        .parse()
        .unwrap()
}
fn rss() -> u64 {
    field("/proc/self/smaps_rollup", "Rss:", 1)
}
fn cpu() -> u64 {
    field("/proc/thread-self/schedstat", "", 0)
}
fn faults() -> u64 {
    field("/proc/self/stat", "", 9)
}
fn peak() -> u64 {
    field("/proc/self/status", "VmHWM:", 1)
}
fn length(i: usize, seed: usize, phase: usize) -> usize {
    SIZES[((i * 5 + seed) ^ ((i / 8) + phase)) & 7]
}
fn byte(i: usize, seed: usize) -> u8 {
    (1 + (i * 127 + seed) % 255) as u8
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let depth = args[1].parse::<usize>().unwrap();
    let seed = args[2].parse::<usize>().unwrap();
    let rotate = args[3] == "rotate";
    let reuse = args[4] == "reuse";
    let paced = args[5] == "paced";
    let batch = depth * W;
    let waves = REQUESTS / batch;
    assert_eq!(REQUESTS % batch, 0);
    assert_eq!(depth % 8, 0);
    assert!(waves >= 10);
    let queued = batch * 8064;
    let interval = Duration::from_nanos(5500 * batch as u64);
    let baseline = rss();
    let queues: Vec<_> = (0..W)
        .map(|_| Mutex::new((0..depth).map(|_| Vec::<u8>::new()).collect::<Vec<_>>()))
        .collect();
    let (ready, begin, filled, release, drained, retire, retired, exit) = (
        Barrier::new(W + 1),
        Barrier::new(W + 1),
        Barrier::new(W + 1),
        Barrier::new(W + 1),
        Barrier::new(W + 1),
        Barrier::new(W + 1),
        Barrier::new(W + 1),
        Barrier::new(W + 1),
    );
    let mut wall = 0;
    let mut active = 0;
    let mut init = 0;
    let mut first8 = 0;
    let mut idle = 0;
    let mut idle125 = 0;
    let mut freed = 0;
    let mut hwm = 0;
    let mut full = 0;
    let mut ready_rss = 0;
    let mut late = 0;
    let mut high = 0;
    let mut faults_delta = 0;
    let mut slots = 0;
    let mut totals = [0u64; 6];
    let mut ns = vec![0u64; waves];
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for who in 0..W {
            let queues = &queues;
            let (ready, begin, filled, release, drained, retire, retired, exit) = (
                &ready, &begin, &filled, &release, &drained, &retire, &retired, &exit,
            );
            handles.push(scope.spawn(move || {
                let mut result = [0u64; 6];
                let mut start = 0;
                ready.wait();
                for wave in 0..=waves {
                    let phase = (wave.saturating_sub(1)) * usize::from(rotate);
                    let offset = wave.saturating_sub(1) * batch;
                    if wave == 1 {
                        start = cpu();
                    }
                    begin.wait();
                    {
                        let mut inbox = queues[(who + 1) % W].lock().unwrap();
                        for (j, v) in inbox.iter_mut().enumerate() {
                            let i = offset + who * depth + j;
                            let n = length(i, seed, phase);
                            assert!(v.is_empty());
                            let needs = v.capacity() < n;
                            if needs {
                                v.try_reserve_exact(n).unwrap();
                            }
                            v.resize(n, byte(i, seed));
                            if wave > 0 && needs {
                                result[2] += 1;
                                if wave > 8 {
                                    result[3] += 1;
                                }
                            }
                        }
                    }
                    filled.wait();
                    release.wait();
                    {
                        let mut inbox = queues[who].lock().unwrap();
                        for (j, v) in inbox.iter_mut().enumerate() {
                            let i = offset + ((who + W - 1) % W) * depth + j;
                            let n = length(i, seed, phase);
                            let val = byte(i, seed);
                            assert_eq!(v.len(), n);
                            assert!(v.iter().all(|&b| b == val));
                            if wave > 0 {
                                result[0] += (i as u64 + 1) * (n as u64 + 1) * (v[0] as u64);
                                result[1] += n as u64;
                            }
                            if reuse && v.capacity() <= 16384 {
                                v.clear()
                            } else {
                                if reuse && wave > 0 {
                                    result[4] += 1;
                                }
                                *v = Vec::new();
                            }
                        }
                    }
                    drained.wait();
                }
                result[5] = cpu() - start;
                retire.wait();
                {
                    for v in queues[who].lock().unwrap().iter_mut() {
                        *v = Vec::new();
                    }
                }
                retired.wait();
                exit.wait();
                result
            }));
        }
        ready.wait();
        ready_rss = rss();
        let init_start = Instant::now();
        begin.wait();
        filled.wait();
        assert_eq!(
            queues
                .iter()
                .map(|q| q.lock().unwrap().iter().map(Vec::len).sum::<usize>())
                .sum::<usize>(),
            queued
        );
        full = rss();
        release.wait();
        drained.wait();
        init = init_start.elapsed().as_nanos();
        let pf = faults();
        let entered = cpu();
        let epoch = Instant::now();
        for r in 0..waves {
            let due = epoch + interval * r as u32;
            if paced {
                if let Some(sleep) = due.checked_duration_since(Instant::now()) {
                    thread::sleep(sleep);
                }
            }
            let tick = Instant::now();
            begin.wait();
            filled.wait();
            release.wait();
            drained.wait();
            ns[r] = tick.elapsed().as_nanos() as u64;
            active += ns[r];
            if paced && Instant::now() > due + interval {
                late += 1;
            }
            if r == 7 {
                first8 = epoch.elapsed().as_nanos();
            }
        }
        wall = epoch.elapsed().as_nanos();
        totals[5] = cpu() - entered;
        faults_delta = faults() - pf;
        high = peak();
        idle = rss();
        slots = queues
            .iter()
            .map(|q| {
                q.lock()
                    .unwrap()
                    .iter()
                    .map(|v| {
                        assert!(v.is_empty());
                        assert!(v.capacity() <= 16384);
                        v.capacity()
                    })
                    .sum::<usize>()
            })
            .sum::<usize>();
        thread::sleep(Duration::from_millis(125));
        idle125 = rss();
        retire.wait();
        retired.wait();
        freed = rss();
        hwm = peak();
        exit.wait();
        for h in handles {
            for (total, val) in totals.iter_mut().zip(h.join().unwrap()) {
                *total += val;
            }
        }
    });
    let joined = rss();
    ns.sort_unstable();
    let p95 = ns[(waves * 95 - 1) / 100];
    let [digest, total, grows, after8, evict, cputime] = totals;
    assert_eq!(total, 330301440);
    assert_eq!(evict, 0);
    assert_eq!(
        slots,
        if !reuse {
            0
        } else if rotate {
            batch * 16384
        } else {
            queued
        }
    );
    assert_eq!(
        after8,
        if reuse {
            0
        } else {
            ((waves - 8) * batch) as u64
        }
    );
    assert!(cputime > 0);
    println!(
        "{queued},{digest},{total},{waves},{init},{wall},{active},{first8},{p95},{late},{cputime},{faults_delta},{grows},{after8},{evict},{slots},{baseline},{ready_rss},{full},{high},{idle},{idle125},{freed},{hwm},{joined}"
    );
}
