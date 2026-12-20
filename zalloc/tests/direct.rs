//! `ZAlloc` called directly as a value (the global allocator here is `System`), against the randomized
//! checker on many threads, with size 0, and with every boundary size x alignment up to 8192.
use std::alloc::{GlobalAlloc, Layout, System};
use std::thread;
use zalloc::{ZAlloc, check};

#[test]
fn baseline_system_passes_checker() {
    for seed in 0..3 {
        unsafe { check::stress(&System, seed, 20_000, 300, true) };
    }
}

#[test]
fn zalloc_passes_checker_on_many_threads() {
    let hs: Vec<_> = (0..8u64)
        .map(|t| thread::spawn(move || unsafe { check::stress(&ZAlloc, 1000 + t, 15_000, 400, t % 2 == 0) }))
        .collect();
    for h in hs {
        h.join().unwrap();
    }
}

/// A non-`'static` `ZAlloc` value (on the stack, moved, dropped) shares the global state; nothing is keyed
/// by the value's address (the use-after-free found in `rust-tricks/alloc` REVIEW F1 cannot happen).
#[test]
fn values_may_move_and_drop() {
    let l = Layout::from_size_align(40, 8).unwrap();
    let a = ZAlloc;
    let p = unsafe { a.alloc(l) };
    let b = Box::new(a);
    let _ = a;
    unsafe { b.dealloc(p, l) };
    drop(b);
    let h = thread::spawn(move || {
        let c = ZAlloc;
        let q = unsafe { c.alloc(l) };
        q as usize
    })
    .join()
    .unwrap();
    // A block from an ended thread, freed through yet another value.
    unsafe { ZAlloc.dealloc(h as *mut u8, l) };
}

/// Size 0 is outside the `GlobalAlloc` contract, but `ZAlloc` gives a usable aligned block anyway.
#[test]
fn zero_size_direct() {
    for align in [1usize, 8, 16, 64, 4096, 8192] {
        let l = Layout::from_size_align(0, align).unwrap();
        unsafe {
            let p = ZAlloc.alloc(l);
            assert!(!p.is_null() && p as usize % align == 0);
            let p = ZAlloc.realloc(p, l, 10);
            assert!(!p.is_null() && p as usize % align == 0);
            ZAlloc.dealloc(p, Layout::from_size_align(10, align).unwrap());
        }
    }
}

/// Every class boundary and alignment up to 8192, comparing contents with `System` copies.
#[test]
fn boundaries_match_system() {
    let mut sizes: Vec<usize> = zalloc::sizes::BLOCK_SIZE.iter().flat_map(|&b| [b as usize - 1, b as usize, b as usize + 1]).collect();
    sizes.extend([1, 2, 3, 300_000, 4 << 20]);
    let mut align = 1;
    while align <= 8192 {
        for &s in &sizes {
            let l = Layout::from_size_align(s, align).unwrap();
            unsafe {
                let a = ZAlloc.alloc(l);
                let b = System.alloc(l);
                assert!(!a.is_null() && a as usize % align == 0, "{l:?}");
                for i in (0..s).step_by(61) {
                    *a.add(i) = (i * 13) as u8;
                    *b.add(i) = (i * 13) as u8;
                }
                let grow = s * 2 + 3;
                let a = ZAlloc.realloc(a, l, grow);
                let b = System.realloc(b, l, grow);
                assert_eq!(a as usize % align, 0);
                for i in (0..s).step_by(61) {
                    assert_eq!(*a.add(i), *b.add(i), "{l:?} -> {grow} byte {i}");
                }
                let gl = Layout::from_size_align(grow, align).unwrap();
                ZAlloc.dealloc(a, gl);
                System.dealloc(b, gl);
            }
        }
        align *= 2;
    }
}

/// Realloc resizes in place when the new size fits the block and at most half is left over.
#[test]
fn realloc_in_place_within_class() {
    unsafe {
        let l = Layout::from_size_align(100, 8).unwrap();
        let p = ZAlloc.alloc(l);
        let usable = zalloc::usable_size(p, l);
        assert_eq!(usable, 112);
        let q = ZAlloc.realloc(p, l, 112);
        assert_eq!(p, q, "grows in place within the block");
        let r = ZAlloc.realloc(q, Layout::from_size_align(112, 8).unwrap(), 60);
        assert_eq!(r, q, "shrinks in place when at least half is used");
        let s = ZAlloc.realloc(r, Layout::from_size_align(60, 8).unwrap(), 20);
        assert_ne!(s, r, "moves when most of the block would be wasted");
        ZAlloc.dealloc(s, Layout::from_size_align(20, 8).unwrap());
        // Large blocks grow by mremap and keep contents.
        let l = Layout::from_size_align(1 << 20, 4096).unwrap();
        let p = ZAlloc.alloc(l);
        std::ptr::write_bytes(p, 7, 1 << 20);
        let q = ZAlloc.realloc(p, l, 16 << 20);
        assert_eq!(q as usize % 4096, 0);
        assert!(std::slice::from_raw_parts(q, 1 << 20).iter().all(|&b| b == 7));
        ZAlloc.dealloc(q, Layout::from_size_align(16 << 20, 4096).unwrap());
    }
}

/// `alloc_zeroed` of fresh-page blocks skips the memset but still reads zero, after reuse too.
#[test]
fn zeroed_blocks_after_dirty_reuse() {
    unsafe {
        for &s in &[1500usize, 4000, 9000, 60_000, 131_072] {
            let l = Layout::from_size_align(s, 8).unwrap();
            let ps: Vec<*mut u8> = (0..40).map(|_| ZAlloc.alloc_zeroed(l)).collect();
            for &p in &ps {
                assert!(std::slice::from_raw_parts(p, s).iter().all(|&b| b == 0));
                std::ptr::write_bytes(p, 0xFF, s);
            }
            for p in ps {
                ZAlloc.dealloc(p, l);
            }
            let ps: Vec<*mut u8> = (0..40).map(|_| ZAlloc.alloc_zeroed(l)).collect();
            for &p in &ps {
                assert!(std::slice::from_raw_parts(p, s).iter().all(|&b| b == 0));
            }
            for p in ps {
                ZAlloc.dealloc(p, l);
            }
        }
    }
}

/// Impossible requests fail with null.
#[test]
fn impossible_requests_fail() {
    unsafe {
        for align in [8usize, 4096, 1 << 20] {
            let l = Layout::from_size_align(isize::MAX as usize / 2, align).unwrap();
            assert!(ZAlloc.alloc(l).is_null());
        }
    }
}
