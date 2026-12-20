//! Independent review of zalloc v2 (reviewer's own stress; not part of the frozen harness).
//! usage: zr_v2 MODE [args]
//!   last ROUNDS FREERS       abandoned-segment last-free races (adopters, heapless pthreads, short-lived freers)
//!   fork SECS                fork during last-free/adoption churn; child frees parent blocks, allocates, checks
//!   large SECS THREADS       realloc chains (sizes 1 B..24 MiB, align 1..8192), cross-thread frees, data checks
//!   amp                      large-cache RSS amplification probe
//!   rss SECS                 mixed worst-case churn, prints RSS + live segments every 10 s
use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};
use std::sync::{Arc, Barrier, Mutex};
use std::time::{Duration, Instant};

#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

#[derive(Clone, Copy, Debug)]
struct Blk { p: usize, size: usize, align: usize, seed: u8 }
unsafe impl Send for Blk {}

static OPS: AtomicUsize = AtomicUsize::new(0);

fn byte(seed: u8, i: usize) -> u8 { (i as u8).wrapping_mul(31) ^ seed ^ ((i >> 8) as u8) }
// Byte i is meaningful iff i < 64 KiB or i % 509 == 0 (a rule on the index only, so it survives realloc).
#[inline] fn idx(from: usize, to: usize) -> impl Iterator<Item = usize> {
    let small = from..to.min(65536);
    let start = from.max(65536);
    let first = start.div_ceil(509) * 509;
    small.chain((first..to.max(first)).step_by(509))
}
fn fill(p: *mut u8, from: usize, to: usize, seed: u8) {
    for i in idx(from, to) { unsafe { *p.add(i) = byte(seed, i) } }
}
fn verify(p: *const u8, n: usize, seed: u8, what: &str) {
    for i in idx(0, n) { if unsafe { *p.add(i) } != byte(seed, i) { panic!("{what}: byte {i} of {n} corrupted at {p:?}"); } }
}
fn alloc_blk(size: usize, align: usize, seed: u8) -> Blk {
    let l = Layout::from_size_align(size, align).unwrap();
    let p = unsafe { if seed & 1 == 0 { GLOBAL.alloc(l) } else { GLOBAL.alloc_zeroed(l) } };
    assert!(!p.is_null() && p as usize % align == 0, "alloc {size}/{align}");
    if seed & 1 == 1 { unsafe { for i in (0..size).step_by(97) { assert_eq!(*p.add(i), 0, "zeroed {size}/{align} byte {i}"); } } }
    fill(p, 0, size, seed);
    Blk { p: p as usize, size, align, seed }
}
fn free_blk(b: Blk) {
    verify(b.p as *const u8, b.size, b.seed, "free");
    unsafe { GLOBAL.dealloc(b.p as *mut u8, Layout::from_size_align(b.size, b.align).unwrap()) };
    OPS.fetch_add(1, Relaxed);
}

fn rss_kb() -> usize {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    s.lines().find(|l| l.starts_with("VmRSS")).unwrap().split_whitespace().nth(1).unwrap().parse().unwrap()
}
fn live_segs() -> (usize, usize) {
    let s = zalloc::stats();
    (s.segments_mapped - s.segments_unmapped - s.segments_spare_now, s.segments_abandoned_now)
}

struct Rng(u64);
impl Rng { fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 } fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize } }

const SIZES: [usize; 10] = [16, 24, 48, 256, 1000, 4000, 9000, 20000, 70000, 131072];
const ALIGNS: [usize; 5] = [8, 16, 32, 64, 256];

/// Raw pthread that never allocates through Rust (heapless zalloc thread) and frees `v`.
fn heapless_free(v: Vec<Blk>, start: Arc<Barrier>) {
    struct A { v: Vec<Blk>, start: Arc<Barrier> }
    extern "C" fn run(a: *mut libc::c_void) -> *mut libc::c_void {
        let a = unsafe { Box::from_raw(a as *mut A) };
        a.start.wait();
        // `a` itself was allocated by the parent: freeing it here is one more remote free.
        let A { v, start } = *a;
        for b in v.iter() { free_blk(*b); }
        drop(start);
        drop(v);
        std::ptr::null_mut()
    }
    let a = Box::into_raw(Box::new(A { v, start }));
    let mut t: libc::pthread_t = 0;
    assert_eq!(unsafe { libc::pthread_create(&mut t, std::ptr::null(), run, a as *mut _) }, 0);
    PENDING.lock().unwrap().push(t as usize);
}
static PENDING: Mutex<Vec<usize>> = Mutex::new(Vec::new());
fn join_heapless() {
    let v: Vec<usize> = std::mem::take(&mut *PENDING.lock().unwrap());
    for t in v { unsafe { libc::pthread_join(t as libc::pthread_t, std::ptr::null_mut()) }; }
}

/// One round: a producer fills segments and exits (abandons them); `freers` threads (some short-lived std
/// threads, some heapless pthreads) free interleaved blocks at the same instant, the last blocks of every page
/// split across them, while two adopter threads allocate and free the same classes.
fn last_round(round: usize, freers: usize, n: usize) {
    let blocks: Vec<Blk> = std::thread::spawn(move || {
        let mut r = Rng(0x9E37 + round as u64 * 7919);
        (0..n).map(|k| {
            let s = SIZES[(k / 64 + round) % SIZES.len()] + r.below(8);
            alloc_blk(s, ALIGNS[r.below(ALIGNS.len())], (k as u8) | 0)
        }).collect()
    }).join().unwrap();
    let mut parts: Vec<Vec<Blk>> = (0..freers).map(|_| Vec::new()).collect();
    for (k, b) in blocks.into_iter().enumerate() { parts[k % freers].push(b); }
    let start = Arc::new(Barrier::new(freers + 2 + 1));
    let stop = Arc::new(AtomicBool::new(false));
    let mut hs = Vec::new();
    for t in 0..2 {
        let (start, stop) = (start.clone(), stop.clone());
        hs.push(std::thread::spawn(move || {
            let mut r = Rng(77 + t as u64 + round as u64);
            let mut mine: Vec<Blk> = Vec::with_capacity(4096);
            start.wait();
            while !stop.load(Relaxed) {
                for _ in 0..64 { mine.push(alloc_blk(SIZES[r.below(SIZES.len())], 16, r.next() as u8 & !1)); }
                while mine.len() > 2048 { let i = r.below(mine.len()); free_blk(mine.swap_remove(i)); }
            }
            for b in mine { free_blk(b); }
        }));
    }
    for (i, part) in parts.into_iter().enumerate() {
        let start = start.clone();
        if i % 3 == 2 { heapless_free(part, start); continue; }
        hs.push(std::thread::spawn(move || {
            start.wait();
            // free in reverse every other thread so that the last blocks of pages are hit from both ends
            if i % 2 == 0 { for b in part { free_blk(b); } } else { for b in part.into_iter().rev() { free_blk(b); } }
            // exit immediately: a pending remote-free batch is flushed by thread exit
        }));
    }
    start.wait();
    std::thread::sleep(Duration::from_millis(2));
    stop.store(true, Relaxed);
    for h in hs { h.join().unwrap(); }
    join_heapless();
}

fn mode_last(rounds: usize, freers: usize) {
    let t0 = Instant::now();
    let (base, _) = live_segs();
    let mut worst = 0;
    let mut stranded_rounds = 0;
    for round in 0..rounds {
        last_round(round, freers, 6000);
        let (live, ab) = live_segs();
        if ab > 0 { stranded_rounds += 1; }
        worst = worst.max(live);
        if round % 50 == 0 || round == rounds - 1 {
            println!("round {round}: live segs {live} (base {base}) abandoned {ab} rss {} MiB ops {}", rss_kb() / 1024, OPS.load(Relaxed));
        }
        assert!(live < base + 200, "live segments grow: {live}");
    }
    println!("LAST PASS rounds={rounds} worst_live={worst} rounds_ending_with_abandoned={stranded_rounds} {:.1}s", t0.elapsed().as_secs_f64());
}

/// Fork while churn runs: the child frees blocks the parent's (nonexistent in the child) threads produced,
/// allocates every class and large sizes with checks, starts one raw pthread, and must exit 0 within 5 s.
fn mode_fork(secs: u64) {
    static STOP: AtomicBool = AtomicBool::new(false);
    static SLOT: Mutex<Vec<Blk>> = Mutex::new(Vec::new());
    let churn: Vec<_> = (0..4).map(|c| std::thread::spawn(move || {
        let mut round = c * 100000;
        while !STOP.load(Relaxed) { last_round(round, 5, 1500); round += 1; }
    })).collect();
    let feeder = std::thread::spawn(|| {
        let mut r = Rng(3);
        while !STOP.load(Relaxed) {
            let v: Vec<Blk> = std::thread::spawn(move || (0..300).map(|k| alloc_blk(SIZES[k % SIZES.len()], 16, k as u8 & !1)).collect()).join().unwrap();
            let mut g = SLOT.lock().unwrap();
            let old = std::mem::replace(&mut *g, v);
            drop(g);
            for b in old { free_blk(b); }
            if r.below(3) == 0 { let big = alloc_blk(200_000 + r.below(4 << 20), 64, 2); free_blk(big); }
        }
    });
    let t0 = Instant::now();
    let (mut forks, mut hung, mut failed) = (0, 0, 0);
    while t0.elapsed() < Duration::from_secs(secs) {
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0);
        if pid == 0 {
            // child: SLOT's mutex may be held by a parent thread -> try_lock only
            let take = SLOT.try_lock().map(|mut g| std::mem::take(&mut *g)).unwrap_or_default();
            for b in take { free_blk(b); }
            let mut v = Vec::new();
            for k in 0..600 { v.push(alloc_blk(SIZES[k % SIZES.len()] + k, [8, 16, 64, 4096][k % 4], k as u8)); }
            for k in 0..8 { v.push(alloc_blk(150_000 << (k % 6), [16, 4096, 8192][k % 3], k as u8)); }
            for b in v { free_blk(b); }
            extern "C" fn t(_: *mut libc::c_void) -> *mut libc::c_void {
                let v: Vec<Blk> = (0..300).map(|k| alloc_blk(SIZES[k % SIZES.len()], 16, 4)).collect();
                for b in v { free_blk(b); }
                std::ptr::null_mut()
            }
            let mut th: libc::pthread_t = 0;
            unsafe { assert_eq!(libc::pthread_create(&mut th, std::ptr::null(), t, std::ptr::null_mut()), 0); libc::pthread_join(th, std::ptr::null_mut()); libc::_exit(0) };
        }
        forks += 1;
        let t1 = Instant::now();
        let mut st = 0;
        loop {
            if unsafe { libc::waitpid(pid, &mut st, libc::WNOHANG) } == pid {
                if !(libc::WIFEXITED(st) && libc::WEXITSTATUS(st) == 0) { failed += 1; eprintln!("child {pid} failed status {st}"); }
                break;
            }
            if t1.elapsed() > Duration::from_secs(5) {
                hung += 1;
                eprintln!("child {pid} HUNG (left stopped for gdb 1st time)");
                if hung == 1 { let _ = std::process::Command::new("gdb").args(["-p", &pid.to_string(), "-batch", "-ex", "thread apply all bt 12"]).status(); }
                unsafe { libc::kill(pid, libc::SIGKILL); libc::waitpid(pid, &mut st, 0); }
                break;
            }
            std::thread::sleep(Duration::from_micros(300));
        }
    }
    STOP.store(true, Relaxed);
    for c in churn { c.join().unwrap(); }
    feeder.join().unwrap();
    let (live, ab) = live_segs();
    println!("FORK {} forks={forks} hung={hung} failed={failed} live={live} abandoned={ab} rss={} MiB", if hung + failed == 0 { "PASS" } else { "FAIL" }, rss_kb() / 1024);
    if hung + failed > 0 { std::process::exit(1); }
}

fn mode_large(secs: u64, threads: usize) {
    static STOP: AtomicBool = AtomicBool::new(false);
    let shared: Arc<Vec<Mutex<Option<Blk>>>> = Arc::new((0..64).map(|_| Mutex::new(None)).collect());
    let aligns = [1usize, 8, 16, 32, 64, 128, 512, 1024, 4096, 8192, 16384];
    // deterministic sweep first: every align x boundary-ish sizes, realloc up/down with content checks
    let sizes = [1usize, 4096, 131072, 131073, 135000, 262144, 524288, 1 << 20, 3 << 20, (4 << 20) + 1, 16 << 20, (16 << 20) + 4096, 24 << 20];
    for &a in &aligns { for &s in &sizes { for &t in &sizes {
        let b = alloc_blk(s, a, 0x40);
        let q = unsafe { GLOBAL.realloc(b.p as *mut u8, Layout::from_size_align(s, a).unwrap(), t) };
        assert!(!q.is_null() && q as usize % a == 0, "realloc {s}->{t} align {a}");
        verify(q, s.min(t), 0x40, &format!("realloc sweep {s}->{t} align {a} p={:#x} q={q:?}", b.p));
        fill(q, 0, t, 0x41);
        free_blk(Blk { p: q as usize, size: t, align: a, seed: 0x41 });
    }}}
    println!("large sweep ok");
    let hs: Vec<_> = (0..threads).map(|t| { let shared = shared.clone(); std::thread::spawn(move || {
        let mut r = Rng(1234 + t as u64);
        let mut n = 0usize;
        while !STOP.load(Relaxed) {
            let a = aligns[r.below(aligns.len())];
            let mut sz = 100_000 + r.below(300_000);
            let mut b = alloc_blk(sz, a, (r.next() as u8) & !1);
            for _ in 0..(1 + r.below(12)) {
                let ns = match r.below(4) { 0 => sz / (1 + r.below(5)), 1 => sz + 1 + r.below(sz), _ => (sz * 2).min(24 << 20) };
                let ns = ns.max(1);
                let q = unsafe { GLOBAL.realloc(b.p as *mut u8, Layout::from_size_align(sz, a).unwrap(), ns) };
                assert!(!q.is_null() && q as usize % a == 0, "realloc {sz}->{ns} align {a}");
                verify(q, sz.min(ns), b.seed, "realloc chain");
                if ns > sz { fill(q, sz, ns, b.seed); }
                b = Blk { p: q as usize, size: ns, align: a, seed: b.seed };
                sz = ns;
                n += 1;
            }
            // cross-thread: swap into a shared slot, free whatever was there
            let i = r.below(shared.len());
            let old = shared[i].lock().unwrap().replace(b);
            if let Some(o) = old { free_blk(o); }
            if r.below(50) == 0 { std::thread::spawn(|| { let b = alloc_blk(140_000, 16, 2); free_blk(b); }).join().unwrap(); }
        }
        n
    })}).collect();
    let t0 = Instant::now();
    let mut peak = 0;
    while t0.elapsed() < Duration::from_secs(secs) {
        std::thread::sleep(Duration::from_secs(5));
        let r = rss_kb() / 1024; peak = peak.max(r);
        println!("t={:>4}s rss {r} MiB", t0.elapsed().as_secs());
    }
    STOP.store(true, Relaxed);
    let n: usize = hs.into_iter().map(|h| h.join().unwrap()).sum();
    for s in shared.iter() { if let Some(b) = s.lock().unwrap().take() { free_blk(b); } }
    println!("LARGE PASS reallocs={n} peak_rss={peak} MiB end_rss={} MiB", rss_kb() / 1024);
}

/// The best-fit-up-to-4x cache: free 16 MiB blocks, then allocate 4 MiB+1 blocks and keep them.
fn mode_amp() {
    let mut keep = Vec::new();
    let mut live = 0usize;
    for round in 0..8 {
        let big: Vec<Blk> = (0..4).map(|_| alloc_blk((16 << 20) - 4096, 16, 2)).collect();
        for b in big { free_blk(b); }
        for _ in 0..4 { let b = alloc_blk((4 << 20) + 1, 16, 2); live += b.size; keep.push(b); }
        println!("round {round}: live {} MiB rss {} MiB", live >> 20, rss_kb() / 1024);
    }
    println!("AMP live={} MiB rss={} MiB ratio={:.2}", live >> 20, rss_kb() / 1024, (rss_kb() as f64 / 1024.0) / (live >> 20) as f64);
    for b in keep { free_blk(b); }
}

/// Worst-case churn for RSS: thread churn with cross-thread frees (keeper pattern), short freers that exit,
/// large realloc chains. Live set is bounded by construction.
fn mode_rss(secs: u64) {
    static STOP: AtomicBool = AtomicBool::new(false);
    let mut hs = Vec::new();
    for k in 0..6 { hs.push(std::thread::spawn(move || {
        let mut keep: std::collections::VecDeque<Blk> = Default::default();
        let mut r = Rng(5 + k);
        while !STOP.load(Relaxed) {
            let v: Vec<Blk> = std::thread::spawn(move || {
                let mut r = Rng(99 + k);
                let v: Vec<Blk> = (0..200).map(|_| alloc_blk(SIZES[r.below(9)], 16, 2)).collect();
                Box::leak(Box::new([0u8; 48])); // one leaked block per short thread, as review f2
                v
            }).join().unwrap();
            keep.extend(v);
            while keep.len() > 3000 {
                // hand half of the old blocks to a short thread that frees them and exits
                let give: Vec<Blk> = keep.drain(..200).collect();
                if r.below(2) == 0 { std::thread::spawn(move || { for b in give { free_blk(b); } }).join().unwrap(); }
                else { for b in give { free_blk(b); } }
            }
        }
        for b in keep { free_blk(b); }
    })); }
    hs.push(std::thread::spawn(|| { let mut r = Rng(42); let mut v: Vec<Blk> = Vec::new();
        while !STOP.load(Relaxed) {
            let mut b = alloc_blk(130_000, 16, 2);
            for _ in 0..8 { let ns = (b.size * 2).min(8 << 20); let q = unsafe { GLOBAL.realloc(b.p as *mut u8, Layout::from_size_align(b.size, 16).unwrap(), ns) }; fill(q, b.size, ns, 2); b = Blk { p: q as usize, size: ns, align: 16, seed: 2 }; }
            v.push(b); if v.len() > 4 { let i = r.below(v.len()); free_blk(v.swap_remove(i)); }
        }
        for b in v { free_blk(b); } }));
    let t0 = Instant::now();
    let mut samples = Vec::new();
    while t0.elapsed() < Duration::from_secs(secs) {
        std::thread::sleep(Duration::from_secs(10));
        let (live, ab) = live_segs();
        let r = rss_kb() / 1024;
        samples.push(r);
        println!("t={:>4}s rss {r} MiB live_segs {live} abandoned {ab} ops {}", t0.elapsed().as_secs(), OPS.load(Relaxed));
    }
    STOP.store(true, Relaxed);
    for h in hs { h.join().unwrap(); }
    let n = samples.len();
    let first: usize = samples[..n / 3].iter().max().copied().unwrap_or(0);
    let last: usize = samples[2 * n / 3..].iter().max().copied().unwrap_or(0);
    println!("RSS first-third max {first} MiB, last-third max {last} MiB; end rss {} MiB live_segs {:?}", rss_kb() / 1024, live_segs());
}


/// The rss-mode realloc thread alone (alloc 130 kB, realloc x2 eight times to 8 MiB, keep 4), optional churn threads.
fn mode_rchain(secs: u64, churners: usize) {
    static STOP: AtomicBool = AtomicBool::new(false);
    let hs: Vec<_> = (0..churners).map(|k| std::thread::spawn(move || { let mut n = 0u64; while !STOP.load(Relaxed) {
        let v: Vec<Blk> = std::thread::spawn(move || { let mut r = Rng(9 + k as u64); (0..200).map(|_| alloc_blk(SIZES[r.below(9)], 16, 2)).collect() }).join().unwrap();
        for b in v { free_blk(b); } n += 1; } n })).collect();
    let t0 = Instant::now(); let mut r = Rng(42); let mut v: Vec<Blk> = Vec::new(); let mut it = 0u64;
    while t0.elapsed() < Duration::from_secs(secs) {
        let mut b = alloc_blk(130_000, 16, 2);
        for _ in 0..8 { let ns = (b.size * 2).min(8 << 20); let q = unsafe { GLOBAL.realloc(b.p as *mut u8, Layout::from_size_align(b.size, 16).unwrap(), ns) }; fill(q, b.size, ns, 2); b = Blk { p: q as usize, size: ns, align: 16, seed: 2 }; }
        v.push(b); if v.len() > 4 { let i = r.below(v.len()); free_blk(v.swap_remove(i)); }
        it += 1;
    }
    STOP.store(true, Relaxed);
    let churn: u64 = hs.into_iter().map(|h| h.join().unwrap()).sum();
    for b in v { free_blk(b); }
    println!("RCHAIN chains/s {:.0} churn-threads/s {:.0} rss {} MiB", it as f64 / secs as f64, churn as f64 / secs as f64, rss_kb() / 1024);
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let arg = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match a.get(1).map(|s| s.as_str()) {
        Some("last") => mode_last(arg(2, 200) as usize, arg(3, 8) as usize),
        Some("fork") => mode_fork(arg(2, 60)),
        Some("large") => mode_large(arg(2, 60), arg(3, 8) as usize),
        Some("amp") => mode_amp(),
        Some("rchain") => mode_rchain(arg(2, 10), arg(3, 0) as usize),
        Some("rss") => mode_rss(arg(2, 600)),
        _ => { eprintln!("usage: zr_v2 last|fork|large|amp|rss ..."); std::process::exit(2) }
    }
}
