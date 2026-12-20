//! Adversarial review tests (REVIEW.md). Failing tests are kept on purpose: each documents a finding.
//! Run alone: `cargo test --release --test review -- --test-threads=1`.
use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicUsize, Ordering::*};
use std::time::{Duration, Instant};

#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

fn live_segments() -> isize {
    let s = zalloc::stats();
    s.segments_mapped as isize - s.segments_unmapped as isize - s.segments_spare_now as isize
}

// ---- F1: segments adopted by the orphan heap are stranded -------------------------------------------

static LATE_SIZE: AtomicUsize = AtomicUsize::new(0);
extern "C" fn late_alloc(_: *mut libc::c_void) {
    // Runs after zalloc's own key destructor: TLS is DEAD, so this goes through the orphan heap,
    // which adopts abandoned segments when its queue runs dry.
    let sz = LATE_SIZE.load(Relaxed);
    let v: Vec<Vec<u8>> = (0..24).map(|_| vec![1u8; sz]).collect();
    drop(v);
}

/// Producer threads leave 4 KiB blocks behind (their segments are abandoned); a thread with a late
/// pthread-key destructor then allocates through the orphan heap; then main frees every block.
/// Every block is freed, so the number of live segments should return to its baseline. It doesn't:
/// segments the orphan adopted stay owned by it, and the frees into them only land on `thread_free`.
#[test]
fn orphan_adoption_does_not_strand_segments() {
    let _w = vec![0u8; 16]; // make sure zalloc's key exists before ours
    let mut key: libc::pthread_key_t = 0;
    unsafe { assert_eq!(libc::pthread_key_create(&mut key, Some(late_alloc)), 0) };
    let key = key as usize;
    // Warm up so main's own pages exist.
    let base_round = |round: usize| {
        let ptrs: Vec<usize> = std::thread::spawn(|| (0..3000).map(|_| Box::into_raw(Box::new([7u8; 4000])) as usize).collect())
            .join()
            .unwrap();
        LATE_SIZE.store(100_000 + (round % 3) * 4096, Relaxed);
        std::thread::spawn(move || unsafe {
            libc::pthread_setspecific(key as libc::pthread_key_t, 1 as *const libc::c_void);
        })
        .join()
        .unwrap();
        for p in ptrs {
            drop(unsafe { Box::from_raw(p as *mut [u8; 4000]) });
        }
    };
    base_round(0);
    let before = live_segments();
    for r in 1..=40 {
        base_round(r);
    }
    // Give main's heap every chance to sweep/adopt.
    for _ in 0..20 {
        let v: Vec<Box<[u8; 4000]>> = (0..2000).map(|_| Box::new([1u8; 4000])).collect();
        drop(v);
    }
    let after = live_segments();
    let st = zalloc::stats();
    eprintln!("live segments before={before} after={after} stats={st:?}");
    assert!(after - before < 8, "{} segments stranded after all blocks were freed", after - before);
}

// ---- F2: fork while other threads hold a global lock ---------------------------------------------
//
// Replaced by the independent reviewer (see REVIEW.md, "F2 test replaced"). The first version of this test
// started a std::thread in the forked child. That can never pass with any allocator: std's thread start
// takes std's own `stack_overflow::thread_info` mutex, which a parent thread may hold at fork time. Measured
// with the same test under glibc malloc and mimalloc, children hung there too. This version starts no std
// thread in the child (a raw pthread_create instead) and makes the child do much more allocator work.

static F2_SLOT: [AtomicUsize; 256] = [const { AtomicUsize::new(0) }; 256];

/// Sizes from 1 B to 6 MiB: 2^k - 1, 2^k, 2^k + 1 and 1.5 * 2^k for every k up to 4 MiB.
fn f2_sizes() -> Vec<usize> {
    let mut v = vec![1usize, 2, 3];
    let mut p = 8usize;
    while p <= 4 << 20 {
        v.extend([p - 1, p, p + 1, p + p / 2]);
        p *= 2;
    }
    v
}
fn f2_tag(sizes: &[usize], n: usize) -> u8 {
    (sizes.iter().position(|&s| s == n).unwrap() as u8) | 1
}
fn f2_fill(p: *mut u8, n: usize, tag: u8) {
    unsafe {
        std::ptr::write_bytes(p, tag, n.min(256));
        *p.add(n - 1) = tag;
    }
}
fn f2_check(p: *const u8, n: usize, tag: u8) -> bool {
    unsafe { (0..n.min(256)).all(|i| *p.add(i) == tag) && *p.add(n - 1) == tag }
}

/// Every size class (1 B .. 6 MiB) and alignment (8 .. 4096): alloc / alloc_zeroed, check, realloc,
/// free in a shuffled order, three rounds. Half of the survivors go to `out` (freed by another thread).
fn f2_churn_all(seed: u64, out: &mut Vec<(usize, usize, usize)>) -> bool {
    use std::alloc::{alloc, alloc_zeroed, dealloc, realloc};
    let sz = f2_sizes();
    let (mut ok, mut x) = (true, seed | 1);
    let mut live: Vec<(usize, usize, usize)> = Vec::new();
    for round in 0..3 {
        for (si, &n) in sz.iter().enumerate() {
            let reps = if n <= 1024 { 40 } else if n <= 65536 { 8 } else { 2 };
            for r in 0..reps {
                let align = 8usize << ((si + r + round) % 10);
                let l = Layout::from_size_align(n, align).unwrap();
                let zero = (r + round) % 3 == 0;
                let p = unsafe { if zero { alloc_zeroed(l) } else { alloc(l) } };
                if p.is_null() || p as usize % align != 0 {
                    return false;
                }
                if zero && !f2_check(p, n, 0) {
                    ok = false;
                }
                f2_fill(p, n, f2_tag(&sz, n));
                live.push((p as usize, n, align));
            }
        }
        let mut i = 0;
        while i < live.len() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let (p, n, a) = live[i];
            if !f2_check(p as *const u8, n, f2_tag(&sz, n)) {
                ok = false;
            }
            match x % 4 {
                0 | 1 => {
                    unsafe { dealloc(p as *mut u8, Layout::from_size_align(n, a).unwrap()) };
                    live.swap_remove(i);
                    continue;
                }
                2 => {
                    let n2 = sz[(x as usize >> 16) % sz.len()];
                    let q = unsafe { realloc(p as *mut u8, Layout::from_size_align(n, a).unwrap(), n2) };
                    if q.is_null() || q as usize % a != 0 {
                        return false;
                    }
                    if !f2_check(q, n.min(n2).min(256), f2_tag(&sz, n)) {
                        ok = false;
                    }
                    f2_fill(q, n2, f2_tag(&sz, n2));
                    live[i] = (q as usize, n2, a);
                }
                _ => {}
            }
            i += 1;
        }
    }
    let half = live.len() / 2;
    out.extend(live.drain(..half));
    for (p, n, a) in live {
        unsafe { dealloc(p as *mut u8, Layout::from_size_align(n, a).unwrap()) };
    }
    ok
}

struct F2Arg {
    blocks: Vec<(usize, usize, usize)>,
    ok: bool,
}
/// A raw pthread in the child (new thread heap, TLS key path): frees the forking thread's blocks
/// (cross-thread frees), runs `f2_churn_all`, and hands half of its blocks back.
extern "C" fn f2_child_thread(arg: *mut libc::c_void) -> *mut libc::c_void {
    let a = unsafe { &mut *(arg as *mut F2Arg) };
    let sz = f2_sizes();
    for &(p, n, al) in &a.blocks {
        a.ok &= f2_check(p as *const u8, n, f2_tag(&sz, n));
        unsafe { std::alloc::dealloc(p as *mut u8, Layout::from_size_align(n, al).unwrap()) };
    }
    a.blocks.clear();
    let mut mine = Vec::new();
    a.ok &= f2_churn_all(77, &mut mine);
    a.blocks = mine;
    std::ptr::null_mut()
}

/// The forked child. It starts no std thread (see the note above).
fn f2_child() -> bool {
    let sz = f2_sizes();
    let mut ok = true;
    // 1. The original child's allocations, first, unchanged.
    let mut v: Vec<Vec<u8>> = Vec::new();
    for k in 0..400 {
        v.push(vec![1u8; 16 + k * 97 % 70_000]);
    }
    // 2. Free blocks made by parent threads that do not exist in the child.
    for s in F2_SLOT.iter() {
        let w = s.swap(0, AcqRel);
        if w != 0 {
            let (p, n) = (w & ((1 << 56) - 1), sz[w >> 56]);
            ok &= f2_check(p as *const u8, n, f2_tag(&sz, n));
            unsafe { std::alloc::dealloc(p as *mut u8, Layout::from_size_align(n, 8).unwrap()) };
        }
    }
    // 3. Every class and alignment on the forking thread, then twice on a new raw pthread.
    let mut handoff = Vec::new();
    ok &= f2_churn_all(12345, &mut handoff);
    for _ in 0..2 {
        let mut arg = F2Arg { blocks: std::mem::take(&mut handoff), ok: true };
        let mut tid: libc::pthread_t = 0;
        let arg_ptr = &mut arg as *mut F2Arg as *mut libc::c_void;
        if unsafe { libc::pthread_create(&mut tid, std::ptr::null(), f2_child_thread, arg_ptr) } != 0 {
            return false;
        }
        unsafe { libc::pthread_join(tid, std::ptr::null_mut()) };
        ok &= arg.ok;
        handoff = std::mem::take(&mut arg.blocks);
    }
    for (p, n, a) in handoff {
        unsafe { std::alloc::dealloc(p as *mut u8, Layout::from_size_align(n, a).unwrap()) };
    }
    ok &= v.iter().all(|b| b.iter().all(|&x| x == 1));
    drop(v);
    ok
}

static F2_STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static F2_MIX_STOP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A parent thread that is inside alloc / realloc / free of every class (1 B .. 6 MiB, so the large-block
/// cache and spares too) at all times, and hands small blocks over through `F2_SLOT` (the child frees them).
fn f2_mixer() {
    use std::alloc::{alloc, dealloc, realloc};
    let sz = f2_sizes();
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    while !F2_MIX_STOP.load(Relaxed) {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let si = (x as usize >> 8) % sz.len();
        let n = sz[si];
        let l = Layout::from_size_align(n, 8).unwrap();
        let p = unsafe { alloc(l) };
        assert!(!p.is_null());
        f2_fill(p, n, f2_tag(&sz, n));
        if x & 1 == 0 || n > 65537 {
            // Large blocks are freed at once: the slots hold at most 256 small blocks.
            let n2 = sz[(x as usize >> 20) % sz.len()];
            let q = unsafe { realloc(p, l, n2) };
            assert!(!q.is_null());
            unsafe { dealloc(q, Layout::from_size_align(n2, 8).unwrap()) };
        } else {
            let old = F2_SLOT[(x as usize >> 32) % F2_SLOT.len()].swap(p as usize | (si << 56), AcqRel);
            if old != 0 {
                let (op, on) = (old & ((1 << 56) - 1), sz[old >> 56]);
                unsafe { dealloc(op as *mut u8, Layout::from_size_align(on, 8).unwrap()) };
            }
        }
    }
}

/// Children forked while 6 threads churn short threads (thread exit -> abandon, adoption), in two phases of
/// up to 30 s: without and then with `f2_mixer` running too. Each child allocates and frees heavily (see
/// `f2_child`) and must exit with status 0 within 5 s; a child that does not is counted as hung, and gdb
/// shows where. A phase also ends when live segments grew by 500 (memory guard); each phase must get at
/// least 20 forks, so an allocator cannot pass by growing memory so fast that hardly any fork is tested.
#[test]
fn f2_fork_child_can_deadlock() {
    let churners: Vec<_> = (0..6)
        .map(|t| {
            std::thread::spawn(move || {
                let mut i = 0usize;
                while !F2_STOP.load(Relaxed) {
                    // Short threads that leak one block each: their segments are abandoned on exit and
                    // adopted by the next short threads, so the ABANDONED lock is taken all the time.
                    std::thread::spawn(move || {
                        let v: Vec<Box<[u8]>> = (0..200).map(|k| vec![k as u8; 64 + (k * 37 + t) % 6000].into_boxed_slice()).collect();
                        Box::leak(Box::new([t as u8; 48]));
                        drop(v);
                    })
                    .join()
                    .unwrap();
                    i += 1;
                }
                i
            })
        })
        .collect();
    let (mut hung, mut failed) = (0usize, 0usize);
    let mut phase_forks = Vec::new();
    for with_mixer in [false, true] {
        F2_MIX_STOP.store(false, Relaxed);
        let mixer = with_mixer.then(|| std::thread::spawn(f2_mixer));
        let deadline = Instant::now() + Duration::from_secs(30);
        let base = live_segments();
        let mut forks = 0usize;
        while Instant::now() < deadline && forks < 1500 && live_segments() - base < 500 {
            let pid = unsafe { libc::fork() };
            assert!(pid >= 0, "fork failed");
            if pid == 0 {
                unsafe { libc::prctl(libc::PR_SET_PTRACER, libc::PR_SET_PTRACER_ANY as libc::c_ulong, 0, 0, 0) };
                let r = std::panic::catch_unwind(f2_child);
                unsafe { libc::_exit(if matches!(r, Ok(true)) { 0 } else { 3 }) };
            }
            forks += 1;
            let t0 = Instant::now();
            let mut status = 0;
            loop {
                let r = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) };
                if r == pid {
                    if !(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0) {
                        failed += 1;
                        eprintln!("child {pid} (fork #{forks}) failed: wait status {status:#x}");
                    }
                    break;
                }
                if t0.elapsed() > Duration::from_secs(5) {
                    hung += 1;
                    if hung <= 2 {
                        let bt = std::process::Command::new("gdb")
                            .args(["-p", &pid.to_string(), "-batch", "-ex", "thread apply all bt 12"])
                            .output()
                            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                            .unwrap_or_default();
                        let frames: Vec<&str> = bt.lines().filter(|l| l.starts_with("#")).take(14).collect();
                        eprintln!("hung child {pid} (fork #{forks}) stack:\n{}", frames.join("\n"));
                    }
                    unsafe {
                        libc::kill(pid, libc::SIGKILL);
                        libc::waitpid(pid, &mut status, 0);
                    }
                    break;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        F2_MIX_STOP.store(true, Relaxed);
        if let Some(m) = mixer {
            m.join().unwrap();
        }
        eprintln!("phase mixer={with_mixer}: forks={forks} hung so far={hung} live segment growth={}", live_segments() - base);
        phase_forks.push(forks);
    }
    F2_STOP.store(true, Relaxed);
    for c in churners {
        let _ = c.join();
    }
    let forks: usize = phase_forks.iter().sum();
    eprintln!("forks={forks} hung={hung} failed={failed}");
    assert_eq!(hung, 0, "{hung} of {forks} forked children deadlocked");
    assert_eq!(failed, 0, "{failed} of {forks} forked children found bad memory or failed");
    assert!(
        phase_forks.iter().all(|&f| f >= 20),
        "forks per phase {phase_forks:?}: live segments grew by 500 (1 GiB) before 20 forks were tested"
    );
}

// ---- Attacks that should pass ----------------------------------------------------------------------

/// Blocks freed by many threads into segments whose owner exits while the frees are in flight.
#[test]
fn remote_frees_race_owner_exit() {
    // Sizes travel as an index into SIZES: 70_000 does not fit in the 16 bits above a 48-bit pointer.
    const SIZES: [usize; 8] = [8, 24, 48, 200, 1000, 3000, 9000, 70_000];
    for round in 0..30 {
        let (tx, rx) = std::sync::mpsc::channel::<Vec<usize>>();
        let producer = std::thread::spawn(move || {
            for b in 0..16 {
                let v: Vec<usize> = (0..500)
                    .map(|k| {
                        let i = (k + b + round) % 8;
                        let p = Box::into_raw(vec![(k % 251) as u8; SIZES[i]].into_boxed_slice());
                        p as *mut u8 as usize | (i << 48)
                    })
                    .collect();
                tx.send(v).unwrap();
            }
            // exits immediately: its segments are abandoned while consumers are still freeing.
        });
        let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));
        let workers: Vec<_> = (0..8)
            .map(|_| {
                let rx = rx.clone();
                std::thread::spawn(move || {
                    loop {
                        let v = match rx.lock().unwrap().recv() {
                            Ok(v) => v,
                            Err(_) => break,
                        };
                        for (k, w) in v.into_iter().enumerate() {
                            let sz = SIZES[w >> 48];
                            let p = (w & ((1 << 48) - 1)) as *mut u8;
                            let s = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, sz)) };
                            assert!(s.iter().all(|&x| x == s[0]), "block corrupted (k={k})");
                        }
                    }
                })
            })
            .collect();
        producer.join().unwrap();
        for w in workers {
            w.join().unwrap();
        }
    }
}

/// Every over-aligned layout up to 64 KiB, realloc'd up and down through class/large boundaries.
#[test]
fn overaligned_realloc_boundaries() {
    let sizes = [1usize, 2, 7, 8, 9, 63, 64, 65, 1023, 1025, 4095, 4097, 8191, 8193, 65535, 131071, 131072, 131073, 200_000, 2 << 20];
    for a in 0..=16 {
        let align = 1usize << a;
        for &s in &sizes {
            for &t in &sizes {
                unsafe {
                    let l = Layout::from_size_align(s, align).unwrap();
                    let p = GLOBAL.alloc(l);
                    assert!(!p.is_null() && p as usize % align == 0);
                    for i in 0..s.min(4096) {
                        *p.add(i) = i as u8;
                    }
                    let q = GLOBAL.realloc(p, l, t);
                    assert!(!q.is_null() && q as usize % align == 0, "realloc {s}->{t} align {align}");
                    for i in 0..s.min(t).min(4096) {
                        assert_eq!(*q.add(i), i as u8, "realloc {s}->{t} align {align} byte {i}");
                    }
                    if t > 0 {
                        *q.add(t - 1) = 0xAB;
                    }
                    GLOBAL.dealloc(q, Layout::from_size_align(t, align).unwrap());
                }
            }
        }
    }
}

/// alloc_zeroed must be zero even after the same memory was dirtied through every path we know of
/// (in-place realloc growth, cut-zeros on fresh pages, cached large mappings, mremap growth).
#[test]
fn zeroed_is_zero_after_dirty_paths() {
    let mut rng = zalloc::prng::Rng::new(9);
    for _ in 0..20_000 {
        let size = match rng.below(3) {
            0 => rng.range(1025, 8192),
            1 => rng.range(8193, 131072),
            _ => rng.range(131073, 4 << 20),
        };
        let align = [8usize, 16, 64, 4096, 8192][rng.below(5) as usize];
        unsafe {
            let l = Layout::from_size_align(size, align).unwrap();
            let p = GLOBAL.alloc(l);
            std::ptr::write_bytes(p, 0xEE, size);
            let grow = (size + rng.range(0, 4096)).min(4 << 20);
            let q = GLOBAL.realloc(p, l, grow);
            std::ptr::write_bytes(q, 0xDD, grow);
            GLOBAL.dealloc(q, Layout::from_size_align(grow, align).unwrap());
            let z = GLOBAL.alloc_zeroed(l);
            let s = std::slice::from_raw_parts(z, size);
            if let Some(i) = s.iter().position(|&b| b != 0) {
                panic!("alloc_zeroed({size}, {align}) byte {i} = {:#x}", s[i]);
            }
            GLOBAL.dealloc(z, l);
        }
    }
}

/// Frees from threads that never allocated (TLS = EMPTY) into abandoned segments, then adoption.
#[test]
fn frees_from_heapless_threads_into_abandoned_segments() {
    for _ in 0..50 {
        let ptrs: Vec<usize> = std::thread::spawn(|| (0..2000).map(|i| Box::into_raw(Box::new([i as u8; 96])) as usize).collect()).join().unwrap();
        let chunks: Vec<Vec<usize>> = ptrs.chunks(250).map(|c| c.to_vec()).collect();
        // Raw pthreads that never call the allocator themselves (std::thread::spawn would allocate).
        extern "C" fn body(arg: *mut libc::c_void) -> *mut libc::c_void {
            let v = unsafe { &*(arg as *const Vec<usize>) };
            for &p in v {
                unsafe {
                    let b = p as *mut [u8; 96];
                    assert!((*b).iter().all(|&x| x == (*b)[0]));
                    GLOBAL.dealloc(b.cast(), Layout::new::<[u8; 96]>());
                }
            }
            std::ptr::null_mut()
        }
        let mut tids = Vec::new();
        for c in &chunks {
            let mut t: libc::pthread_t = 0;
            unsafe { assert_eq!(libc::pthread_create(&mut t, std::ptr::null(), body, c as *const _ as *mut _), 0) };
            tids.push(t);
        }
        for t in tids {
            unsafe { libc::pthread_join(t, std::ptr::null_mut()) };
        }
        // Main now needs pages: it adopts the segments and must collect the foreign frees.
        let v: Vec<Box<[u8; 96]>> = (0..4000).map(|_| Box::new([3u8; 96])).collect();
        assert!(v.iter().all(|b| b[0] == 3 && b[95] == 3));
    }
    assert!(live_segments() < 64, "live segments {}", live_segments());
}

// ---- F3 (nit, outside the GlobalAlloc contract): size 0 with align 16 is only 8-aligned ---------------

/// `tests/direct.rs::zero_size_direct` claims size 0 gives "a usable aligned block anyway"; it only checks
/// the first block of a page. Size 0 rounds to class 0 (8-byte blocks), so every other block is 8 mod 16.
#[test]
fn f3_zero_size_align16_misaligned() {
    let l = Layout::from_size_align(0, 16).unwrap();
    let ps: Vec<*mut u8> = (0..4).map(|_| unsafe { zalloc::ZAlloc.alloc(l) }).collect();
    let bad = ps.iter().filter(|p| **p as usize % 16 != 0).count();
    for p in ps {
        unsafe { zalloc::ZAlloc.dealloc(p, l) };
    }
    assert_eq!(bad, 0, "{bad} of 4 size-0/align-16 blocks are misaligned");
}

// ---- F4: a thread that frees but rarely allocates becomes a sink for other threads' memory ------------

/// T1 fills a segment with 1000-byte blocks and exits (segment abandoned). Main frees ONE block: that free
/// adopts the whole segment into main's heap. T2 then frees all other blocks: they are remote frees into
/// main's pages and sit on `thread_free` until main's slow path happens to collect them. Main only spawns
/// and joins threads (a few small allocations on fast paths), so the memory is never reclaimed: live
/// segments grow by about one per round although every block was freed.
#[test]
fn f4_free_only_owner_strands_adopted_segments() {
    let round = || {
        let ptrs: Vec<usize> =
            std::thread::spawn(|| (0..1800).map(|_| Box::into_raw(Box::new([5u8; 1000])) as usize).collect()).join().unwrap();
        drop(unsafe { Box::from_raw(ptrs[0] as *mut [u8; 1000]) }); // main adopts the segment
        std::thread::spawn(move || {
            for &p in &ptrs[1..] {
                drop(unsafe { Box::from_raw(p as *mut [u8; 1000]) });
            }
        })
        .join()
        .unwrap();
    };
    for _ in 0..5 {
        round();
    }
    let before = live_segments();
    for _ in 0..100 {
        round();
    }
    let after = live_segments();
    eprintln!("live segments before={before} after={after} rss_kb={}", zalloc::workloads::rss_kb());
    assert!(after - before < 10, "{} segments (2 MiB each) held after every block was freed", after - before);
}

// ---- F5 (the big one): thread churn + cross-thread frees grows memory without bound --------------------

/// Long-lived threads spawn short threads that allocate 200 x 1000 B and return them; the long-lived
/// thread keeps the newest 4000 and frees the rest. Live data stays under 4 MiB per keeper, but every
/// abandoned segment ends up adopted (by a free) into a keeper that never allocates 1000 B blocks, and the
/// other keepers' frees into it stay on `thread_free` forever. examples/leak_churn.rs shows ~4 GiB/s growth.
#[test]
fn f5_thread_churn_grows_without_bound() {
    use std::sync::atomic::{AtomicBool, AtomicUsize};
    static STOP: AtomicBool = AtomicBool::new(false);
    static SPAWNS: AtomicUsize = AtomicUsize::new(0);
    static PEAK: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
    let before = live_segments();
    let keepers: Vec<_> = (0..4)
        .map(move |_| {
            std::thread::spawn(move || {
                let mut keep: Vec<Box<[u8]>> = Vec::new();
                while !STOP.load(Relaxed) && SPAWNS.fetch_add(1, Relaxed) < 8000 {
                    let v: Vec<Box<[u8]>> =
                        std::thread::spawn(|| (0..200).map(|k| vec![k as u8; 1000].into_boxed_slice()).collect()).join().unwrap();
                    keep.extend(v);
                    if keep.len() > 4000 {
                        keep.drain(..2000);
                    }
                    PEAK.fetch_max(live_segments() - before, Relaxed);
                    if live_segments() - before > 400 {
                        STOP.store(true, Relaxed); // stop before the machine runs out of memory
                    }
                }
            })
        })
        .collect();
    for k in keepers {
        k.join().unwrap();
    }
    let grown = PEAK.load(Relaxed); // peak while the keepers live (their exit releases everything)
    eprintln!("short threads={} live segments grew by {grown} ({} MiB); live data <= 16 MiB", SPAWNS.load(Relaxed), grown * 2);
    assert!(grown < 40, "live segments grew by {grown} (2 MiB each) for <= 16 MiB of live data");
}
