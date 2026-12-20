//! Review F2, allocator-only: fork() while 6 threads churn short threads (abandon/adopt, pool, spares), then the
//! child allocates across many classes, large blocks included, and exits. No thread is spawned in the child:
//! Rust std's own locks (e.g. its thread-info mutex) are not fork-safe, which is outside the allocator.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

#[test]
fn fork_child_never_deadlocks_in_allocator() {
    static STOP: AtomicBool = AtomicBool::new(false);
    let churners: Vec<_> = (0..6)
        .map(|t| {
            std::thread::spawn(move || {
                while !STOP.load(Relaxed) {
                    std::thread::spawn(move || {
                        let v: Vec<Box<[u8]>> =
                            (0..200).map(|k| vec![k as u8; 64 + (k * 37 + t) % 300_000].into_boxed_slice()).collect();
                        Box::leak(Box::new([t as u8; 48]));
                        drop(v);
                    })
                    .join()
                    .unwrap();
                }
            })
        })
        .collect();
    let deadline = Instant::now() + Duration::from_secs(20);
    let (mut forks, mut hung) = (0usize, 0usize);
    while Instant::now() < deadline && forks < 1500 {
        let pid = unsafe { libc::fork() };
        assert!(pid >= 0);
        if pid == 0 {
            let mut v: Vec<Vec<u8>> = Vec::new();
            for k in 0..400 {
                v.push(vec![1u8; 16 + k * 997 % 300_000]);
            }
            let ok = v.iter().all(|x| x[0] == 1);
            drop(v);
            unsafe { libc::_exit(if ok { 0 } else { 3 }) };
        }
        forks += 1;
        let t0 = Instant::now();
        let mut status = 0;
        loop {
            if unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) } == pid {
                assert!(libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0, "child failed: {status}");
                break;
            }
            if t0.elapsed() > Duration::from_secs(5) {
                hung += 1;
                unsafe {
                    libc::kill(pid, libc::SIGKILL);
                    libc::waitpid(pid, &mut status, 0);
                }
                break;
            }
            std::thread::sleep(Duration::from_micros(200));
        }
    }
    STOP.store(true, Relaxed);
    for c in churners {
        c.join().unwrap();
    }
    eprintln!("forks={forks} hung={hung}");
    assert!(forks > 50);
    assert_eq!(hung, 0, "{hung} of {forks} forked children deadlocked");
}
