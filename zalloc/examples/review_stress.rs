//! Long-running adversarial stress for zalloc (review harness).
//! Usage: review_stress [threads] [seconds] [seed]
//! Many threads, random sizes 0..2 MiB and alignments up to 64 KiB, alloc / alloc_zeroed / realloc,
//! cross-thread frees through shared slots, thread churn (workers exit and are replaced), Rust TLS
//! destructors and late pthread-key destructors that allocate/free after zalloc's own teardown.
//! Every block carries a tag-derived pattern that is checked before free/realloc: overlap or corruption aborts.
use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use zalloc::prng::Rng;

#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

#[derive(Clone, Copy)]
struct Item {
    ptr: usize,
    size: usize,
    align: usize,
    tag: u64,
}

const NSLOTS: usize = 4096;
static SLOTS: [Mutex<Option<Item>>; NSLOTS] = [const { Mutex::new(None) }; NSLOTS];
static STOP: AtomicBool = AtomicBool::new(false);
static OPS: AtomicU64 = AtomicU64::new(0);
static XFREES: AtomicU64 = AtomicU64::new(0);
static THREADS_DONE: AtomicU64 = AtomicU64::new(0);
static LATE: AtomicU64 = AtomicU64::new(0);
static TAGS: AtomicU64 = AtomicU64::new(1);
static KEY: AtomicUsize = AtomicUsize::new(usize::MAX);

#[inline]
fn word(tag: u64, i: usize) -> u64 {
    (tag ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).rotate_left((i & 63) as u32) | 1
}

/// Byte offsets that get checked: first/last 64 bytes and every 512th byte (8-aligned words where possible).
fn positions(size: usize, mut f: impl FnMut(usize)) {
    if size == 0 {
        return;
    }
    let head = size.min(64);
    for i in 0..head {
        f(i);
    }
    let mut i = 64;
    while i + 8 <= size.saturating_sub(64) {
        f(i);
        i += 512;
    }
    for i in size.saturating_sub(64).max(head)..size {
        f(i);
    }
}

fn byte(tag: u64, i: usize) -> u8 {
    (word(tag, i / 8) >> ((i % 8) * 8)) as u8
}

unsafe fn fill(it: &Item) {
    let p = it.ptr as *mut u8;
    positions(it.size, |i| unsafe { p.add(i).write(byte(it.tag, i)) });
}

unsafe fn verify(it: &Item, upto: usize, what: &str) {
    let p = it.ptr as *const u8;
    positions(it.size, |i| {
        if i < upto {
            let got = unsafe { p.add(i).read() };
            if got != byte(it.tag, i) {
                eprintln!(
                    "CORRUPTION ({what}): block {:#x} size {} align {} byte {} got {:#x} want {:#x}",
                    it.ptr, it.size, it.align, i, got, byte(it.tag, i)
                );
                std::process::abort();
            }
        }
    });
}

fn rand_layout(rng: &mut Rng) -> Layout {
    let size = match rng.below(1000) {
        0..=699 => rng.range(1, 1024),
        700..=899 => rng.range(1025, 131072),
        900..=979 => rng.range(131073, 512 << 10),
        _ => rng.range(512 << 10, 2 << 20),
    };
    let align = match rng.below(100) {
        0..=79 => [1, 2, 4, 8, 16][rng.below(5) as usize],
        80..=97 => 1 << rng.range(5, 12),
        _ => 1 << rng.range(13, 16),
    };
    Layout::from_size_align(size, align).unwrap()
}

unsafe fn new_item(rng: &mut Rng) -> Item {
    let l = rand_layout(rng);
    let zero = rng.below(5) == 0;
    let p = unsafe { if zero { GLOBAL.alloc_zeroed(l) } else { GLOBAL.alloc(l) } };
    if p.is_null() {
        eprintln!("OOM for {l:?}");
        std::process::abort();
    }
    if p as usize % l.align() != 0 {
        eprintln!("MISALIGNED {p:p} for {l:?}");
        std::process::abort();
    }
    if zero {
        let mut bad = None;
        positions(l.size(), |i| {
            if bad.is_none() && unsafe { *p.add(i) } != 0 {
                bad = Some(i);
            }
        });
        if l.size() <= 8192 {
            for i in 0..l.size() {
                if unsafe { *p.add(i) } != 0 {
                    bad = Some(i);
                    break;
                }
            }
        }
        if let Some(i) = bad {
            eprintln!("NONZERO alloc_zeroed {p:p} {l:?} byte {i}");
            std::process::abort();
        }
    }
    let it = Item { ptr: p as usize, size: l.size(), align: l.align(), tag: TAGS.fetch_add(1, Relaxed).wrapping_mul(0xD6E8_FEB8_6659_FD93) };
    unsafe { fill(&it) };
    it
}

unsafe fn free_item(it: Item, what: &str) {
    unsafe {
        verify(&it, usize::MAX, what);
        GLOBAL.dealloc(it.ptr as *mut u8, Layout::from_size_align_unchecked(it.size, it.align));
    }
}

unsafe fn realloc_item(rng: &mut Rng, it: Item) -> Item {
    unsafe {
        verify(&it, usize::MAX, "pre-realloc");
        let new_size = match rng.below(4) {
            0 => (it.size / 2).max(1),
            1 => it.size + rng.range(1, 64),
            2 => (it.size * 2).min(3 << 20),
            _ => rand_layout(rng).size(),
        };
        let q = GLOBAL.realloc(it.ptr as *mut u8, Layout::from_size_align_unchecked(it.size, it.align), new_size);
        if q.is_null() {
            eprintln!("realloc null");
            std::process::abort();
        }
        if q as usize % it.align != 0 {
            eprintln!("MISALIGNED realloc {q:p} align {}", it.align);
            std::process::abort();
        }
        let moved = Item { ptr: q as usize, ..it };
        verify(&moved, new_size.min(it.size), "post-realloc prefix");
        let n = Item { ptr: q as usize, size: new_size, align: it.align, tag: TAGS.fetch_add(1, Relaxed).wrapping_mul(0xD6E8_FEB8_6659_FD93) };
        fill(&n);
        n
    }
}

struct TlsGuard(Vec<Box<[u8]>>);
impl Drop for TlsGuard {
    fn drop(&mut self) {
        // Allocate and free during Rust TLS teardown.
        let v: Vec<String> = (0..50).map(|i| format!("tls-dtor-{i}")).collect();
        self.0.push(vec![7u8; 3000].into_boxed_slice());
        drop(v);
    }
}
thread_local! { static GUARD: std::cell::RefCell<TlsGuard> = std::cell::RefCell::new(TlsGuard(Vec::new())); }

/// Runs after zalloc's own pthread-key destructor (our key is created later, so it has a higher index):
/// the thread's heap is gone; allocations go to the orphan heap and frees go remote.
extern "C" fn late_dtor(arg: *mut libc::c_void) {
    LATE.fetch_add(1, Relaxed);
    let mut rng = Rng::new(arg as u64);
    unsafe {
        let mut mine = Vec::with_capacity(8); // allocates through the orphan heap
        for _ in 0..8 {
            mine.push(new_item(&mut rng));
        }
        // Swap some into slots (other threads free them), free the rest; free what we take out.
        for it in mine {
            let s = rng.below(NSLOTS as u64) as usize;
            let old = SLOTS[s].lock().map(|mut g| g.replace(it)).unwrap_or(None);
            if let Some(o) = old {
                free_item(o, "late-dtor");
            }
        }
    }
}

fn worker(seed: u64, ops: usize) {
    let mut rng = Rng::new(seed);
    GUARD.with(|g| g.borrow_mut().0.push(vec![1u8; 100].into_boxed_slice()));
    if rng.below(3) == 0 && std::env::var_os("ZR_NO_LATE").is_none() {
        let k = KEY.load(Relaxed);
        if k != usize::MAX {
            unsafe { libc::pthread_setspecific(k as libc::pthread_key_t, (seed | 1) as *const libc::c_void) };
        }
    }
    let mut local: Vec<Item> = Vec::with_capacity(256);
    for n in 0..ops {
        if STOP.load(Relaxed) {
            break;
        }
        unsafe {
            match rng.below(100) {
                0..=39 => {
                    if local.len() < 256 {
                        local.push(new_item(&mut rng));
                    } else {
                        let i = rng.below(local.len() as u64) as usize;
                        free_item(local.swap_remove(i), "local");
                    }
                }
                40..=59 => {
                    if !local.is_empty() {
                        let i = rng.below(local.len() as u64) as usize;
                        free_item(local.swap_remove(i), "local");
                    }
                }
                60..=69 => {
                    if !local.is_empty() {
                        let i = rng.below(local.len() as u64) as usize;
                        local[i] = realloc_item(&mut rng, local[i]);
                    }
                }
                _ => {
                    // Exchange with a shared slot: what we take out was likely allocated by another thread.
                    let s = rng.below(NSLOTS as u64) as usize;
                    let give = if !local.is_empty() && rng.below(2) == 0 {
                        Some(local.swap_remove(rng.below(local.len() as u64) as usize))
                    } else {
                        None
                    };
                    let got = {
                        let mut g = SLOTS[s].lock().unwrap();
                        let old = g.take();
                        *g = give;
                        old
                    };
                    if let Some(o) = got {
                        XFREES.fetch_add(1, Relaxed);
                        if rng.below(4) == 0 {
                            let o = realloc_item(&mut rng, o); // realloc of a foreign block
                            local.push(o);
                        } else {
                            free_item(o, "cross-thread");
                        }
                    }
                }
            }
        }
        if n % 1024 == 0 {
            OPS.fetch_add(1024, Relaxed);
        }
    }
    // Leave about half of our blocks behind in slots so they are freed after we exit.
    for it in local {
        if rng.below(2) == 0 {
            let s = rng.below(NSLOTS as u64) as usize;
            let old = SLOTS[s].lock().unwrap().replace(it);
            if let Some(o) = old {
                unsafe { free_item(o, "exit-swap") };
            }
        } else {
            unsafe { free_item(it, "exit") };
        }
    }
    THREADS_DONE.fetch_add(1, Relaxed);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let threads: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(16);
    let secs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
    let seed: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    // zalloc's key exists after the first allocation; ours is created afterwards (higher index, runs later).
    let _warm = vec![0u8; 10];
    let mut k: libc::pthread_key_t = 0;
    unsafe { assert_eq!(libc::pthread_key_create(&mut k, Some(late_dtor)), 0) };
    KEY.store(k as usize, Relaxed);
    let start = Instant::now();
    let mut rng = Rng::new(seed);
    let mut handles: Vec<std::thread::JoinHandle<()>> = Vec::new();
    let mut spawned = 0u64;
    let mut last = Instant::now();
    while start.elapsed() < Duration::from_secs(secs) {
        handles.retain(|h| !h.is_finished());
        while handles.len() < threads {
            let s = rng.next_u64();
            let ops = [500, 5_000, 50_000, 300_000][rng.below(4) as usize];
            handles.push(std::thread::spawn(move || worker(s, ops)));
            spawned += 1;
        }
        // The main thread also frees from slots occasionally (a long-lived heap adopting abandoned segments).
        for _ in 0..(if std::env::var_os("ZR_NO_MAIN_FREE").is_some() { 0 } else { 64 }) {
            let s = rng.below(NSLOTS as u64) as usize;
            let got = SLOTS[s].lock().unwrap().take();
            if let Some(o) = got {
                unsafe { free_item(o, "main") };
            }
        }
        if last.elapsed() > Duration::from_secs(30) {
            last = Instant::now();
            let st = zalloc::stats();
            println!(
                "t={:>5}s spawned={} done={} ops={}k xfrees={} late_dtors={} segs mapped={} unmapped={} abandoned_now={} spare={}/{} rss_kb={}",
                start.elapsed().as_secs(),
                spawned,
                THREADS_DONE.load(Relaxed),
                OPS.load(Relaxed) / 1000,
                XFREES.load(Relaxed),
                LATE.load(Relaxed),
                st.segments_mapped,
                st.segments_unmapped,
                st.segments_abandoned_now,
                st.segments_spare_now,
                st.spare_limit,
                zalloc::workloads::rss_kb()
            );
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    STOP.store(true, Relaxed);
    for h in handles {
        h.join().unwrap();
    }
    for s in SLOTS.iter() {
        if let Some(o) = s.lock().unwrap().take() {
            unsafe { free_item(o, "drain") };
        }
    }
    let st = zalloc::stats();
    println!("after drain: live segments = {}", st.segments_mapped as isize - st.segments_unmapped as isize - st.segments_spare_now as isize);
    for _ in 0..50 {
        let v: Vec<Box<[u8; 100]>> = (0..20000).map(|_| Box::new([1u8; 100])).collect();
        drop(v);
    }
    let st = zalloc::stats();
    println!("after main churn: live segments = {}", st.segments_mapped as isize - st.segments_unmapped as isize - st.segments_spare_now as isize);
    println!(
        "DONE ok: {}s spawned={} ops={}k xfrees={} late_dtors={} {:?} rss_kb={}",
        start.elapsed().as_secs(),
        spawned,
        OPS.load(Relaxed) / 1000,
        XFREES.load(Relaxed),
        LATE.load(Relaxed),
        st,
        zalloc::workloads::rss_kb()
    );
}
