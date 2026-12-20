//! The test suite that every global-allocator test binary runs against its `#[global_allocator]`.
#[macro_use]
mod extra;

/// Checksums of the web workloads at `TEST` scale, as `System` computes them (filled in from a System run).
#[allow(dead_code)]
pub const WEB_GOLDEN: [u64; 3] = [16940116064327544488, 3083058555039244852, 272469814];


/// Generates the shared tests for the global allocator in the static `$global`.
#[macro_export]
macro_rules! global_suite {
    ($global:ident) => {
        use zalloc::check;
        use zalloc::prng::Rng;
        use zalloc::workloads;
        use std::alloc::{GlobalAlloc, Layout};
        use std::sync::mpsc;
        use std::thread;

        #[test]
        fn workloads_match_system_exactly() {
            assert_eq!(workloads::checksums(workloads::TEST), workloads::GOLDEN);
        }

        #[test]
        fn random_stress_single_thread() {
            for seed in 0..4 {
                let c = unsafe { check::stress(&$global, seed, 20_000, 300, true) };
                assert!(c.allocs > 1000 && c.reallocs > 1000 && c.frees > 1000);
            }
        }

        #[test]
        fn random_stress_concurrent() {
            let hs: Vec<_> = (0..4u64)
                .map(|t| thread::spawn(move || unsafe { check::stress(&$global, 100 + t, 20_000, 200, false) }))
                .collect();
            for h in hs {
                h.join().unwrap();
            }
        }

        /// Raw blocks allocated on one thread and freed on another, with patterns checked on both sides.
        #[test]
        fn cross_thread_frees_raw() {
            struct Sent(*mut u8, Layout, u8);
            unsafe impl Send for Sent {}
            let (tx, rx) = mpsc::sync_channel::<Sent>(64);
            let (back_tx, back_rx) = mpsc::sync_channel::<Sent>(64);
            let producer = thread::spawn(move || {
                let mut rng = Rng::new(7);
                for i in 0..20_000u32 {
                    let size = check::random_size(&mut rng, false);
                    let align = check::random_align(&mut rng);
                    let layout = Layout::from_size_align(size, align).unwrap();
                    let p = unsafe { $global.alloc(layout) };
                    assert!(!p.is_null());
                    assert_eq!(p as usize % align, 0);
                    unsafe { std::ptr::write_bytes(p, i as u8, size) };
                    tx.send(Sent(p, layout, i as u8)).unwrap();
                    // Also free blocks the other thread allocated.
                    while let Ok(Sent(q, l, tag)) = back_rx.try_recv() {
                        for k in 0..l.size() {
                            assert_eq!(unsafe { *q.add(k) }, tag);
                        }
                        unsafe { $global.dealloc(q, l) };
                    }
                }
                drop(tx);
                for Sent(q, l, _) in back_rx {
                    unsafe { $global.dealloc(q, l) };
                }
            });
            let mut rng = Rng::new(8);
            for Sent(p, l, tag) in rx {
                for k in 0..l.size() {
                    assert_eq!(unsafe { *p.add(k) }, tag, "cross-thread block corrupted");
                }
                unsafe { $global.dealloc(p, l) };
                let size = check::random_size(&mut rng, false);
                let layout = Layout::from_size_align(size, 8).unwrap();
                let q = unsafe { $global.alloc(layout) };
                unsafe { std::ptr::write_bytes(q, 0xAB, size) };
                if back_tx.try_send(Sent(q, layout, 0xAB)).is_err() {
                    unsafe { $global.dealloc(q, layout) };
                }
            }
            drop(back_tx);
            producer.join().unwrap();
        }

        /// Boxes and Vecs made on one thread, checked and dropped on another, in both directions at once.
        #[test]
        fn cross_thread_frees_boxes_both_ways() {
            let (a_tx, a_rx) = mpsc::channel::<Vec<u32>>();
            let (b_tx, b_rx) = mpsc::channel::<Vec<u32>>();
            let a = thread::spawn(move || {
                for i in 0..20_000u32 {
                    a_tx.send(vec![i; 1 + (i as usize % 300)]).unwrap();
                    while let Ok(v) = b_rx.try_recv() {
                        assert!(v.iter().all(|&x| x == v[0]));
                    }
                }
                drop(a_tx);
                for v in b_rx {
                    assert!(v.iter().all(|&x| x == v[0]));
                }
            });
            for v in a_rx {
                assert!(v.iter().all(|&x| x == v[0]));
                assert_eq!(v.len(), 1 + (v[0] as usize % 300));
                let _ = b_tx.send(vec![v[0] ^ 1; v.len()]);
            }
            drop(b_tx);
            a.join().unwrap();
        }

        /// Many short threads, each allocating and freeing (filling a per-thread cache) and then exiting,
        /// some leaving blocks behind for the main thread to free after they are gone.
        #[test]
        fn many_threads_start_and_exit() {
            let mut left: Vec<Vec<Box<[u8]>>> = Vec::new();
            for round in 0..25 {
                let hs: Vec<_> = (0..8)
                    .map(|t| {
                        thread::spawn(move || {
                            let mut rng = Rng::new(round * 100 + t);
                            let mut keep = Vec::new();
                            for i in 0..2000usize {
                                let n = rng.range(1, 1100);
                                let b = vec![i as u8; n].into_boxed_slice();
                                if i % 50 == 0 {
                                    keep.push(b);
                                } else {
                                    drop(b);
                                }
                            }
                            keep
                        })
                    })
                    .collect();
                for h in hs {
                    left.push(h.join().unwrap());
                }
            }
            for keep in left {
                for b in keep {
                    assert!(b.iter().all(|&x| x == b[0]));
                }
            }
        }

        /// A thread whose own TLS destructors free and allocate during teardown.
        #[test]
        fn tls_teardown_frees_and_allocates() {
            struct Late(Vec<Box<[u8; 48]>>);
            impl Drop for Late {
                fn drop(&mut self) {
                    for b in self.0.drain(..) {
                        assert!(b.iter().all(|&x| x == 9));
                    }
                    // Allocate and free during teardown too.
                    let v: Vec<String> = (0..100).map(|i| i.to_string()).collect();
                    assert_eq!(v.len(), 100);
                }
            }
            thread_local! {
                static LATE: std::cell::RefCell<Late> = std::cell::RefCell::new(Late(Vec::new()));
            }
            let hs: Vec<_> = (0..16)
                .map(|_| {
                    thread::spawn(|| {
                        // Free some first so a cache (if any) is in use before LATE is registered, and
                        // register LATE after, so it may run after the cache's own guard.
                        for _ in 0..20 {
                            drop(Box::new([1u8; 48]));
                        }
                        LATE.with(|l| l.borrow_mut().0.extend((0..50).map(|_| Box::new([9u8; 48]))));
                    })
                })
                .collect();
            for h in hs {
                h.join().unwrap();
            }
        }

        #[test]
        fn zero_sized() {
            let b = Box::new(());
            drop(b);
            let v: Vec<u64> = Vec::with_capacity(0);
            assert_eq!(v.capacity(), 0);
            let zs: Vec<()> = vec![(); 1000];
            assert_eq!(zs.len(), 1000);
            let mut v = Vec::<u8>::new();
            v.push(1);
            v.clear();
            v.shrink_to_fit();
            assert_eq!(v.capacity(), 0);
            let s = String::new();
            assert!(s.is_empty());
        }

        #[test]
        fn huge_allocations() {
            let mut v = vec![7u8; 64 << 20];
            v[(64 << 20) - 1] = 8;
            assert_eq!(v[12345], 7);
            assert_eq!(v[(64 << 20) - 1], 8);
            drop(v);
            let z = vec![0u64; 8 << 20];
            assert!(z.iter().step_by(4096).all(|&x| x == 0));
            // A request that can't be met fails cleanly through try_reserve.
            // (black_box keeps LLVM from eliding the unused allocation and assuming it succeeded.)
            let mut w: Vec<u8> = std::hint::black_box(Vec::new());
            assert!(w.try_reserve(std::hint::black_box(isize::MAX as usize / 2)).is_err());
            std::hint::black_box(&mut w);
            let huge = Layout::from_size_align(std::hint::black_box(isize::MAX as usize / 2), 8).unwrap();
            let null = std::hint::black_box(unsafe { $global.alloc(huge) });
            assert!(null.is_null());
        }

        #[test]
        fn alignments_up_to_4096() {
            #[repr(align(4096))]
            struct Page([u8; 4096]);
            #[repr(align(64))]
            struct Line(#[allow(dead_code)] u8);
            let pages: Vec<Box<Page>> = (0..20).map(|i| Box::new(Page([i; 4096]))).collect();
            for (i, p) in pages.iter().enumerate() {
                assert_eq!(&**p as *const Page as usize % 4096, 0);
                assert!(p.0.iter().all(|&x| x == i as u8));
            }
            let lines: Vec<Box<Line>> = (0..1000).map(|i| Box::new(Line(i as u8))).collect();
            for l in &lines {
                assert_eq!(&**l as *const Line as usize % 64, 0);
            }
            let mut align = 1;
            while align <= 4096 {
                for size in [1, 7, 16, 17, 100, 1024, 1025, 4096, 5000, 16384, 16385, 70000] {
                    let l = Layout::from_size_align(size, align).unwrap();
                    unsafe {
                        let p = $global.alloc(l);
                        assert!(!p.is_null() && p as usize % align == 0, "{l:?}");
                        std::ptr::write_bytes(p, 0x5A, size);
                        let z = $global.alloc_zeroed(l);
                        assert!(!z.is_null() && z as usize % align == 0, "{l:?}");
                        assert!(std::slice::from_raw_parts(z, size).iter().all(|&x| x == 0));
                        $global.dealloc(z, l);
                        assert!(std::slice::from_raw_parts(p, size).iter().all(|&x| x == 0x5A));
                        $global.dealloc(p, l);
                    }
                }
                align *= 2;
            }
        }

        #[test]
        fn realloc_grow_and_shrink_keep_contents() {
            for align in [1usize, 8, 16, 32, 4096] {
                let mut size = 1usize;
                let l = Layout::from_size_align(size, align).unwrap();
                let mut p = unsafe { $global.alloc(l) };
                unsafe { *p = 0 };
                // Grow through every class boundary and past the large thresholds, then shrink back.
                let mut sizes: Vec<usize> = (1..=70).map(|k| k * 16 + (k % 3)).collect();
                sizes.extend([1023, 1024, 1025, 2048, 16383, 16384, 16385, 100_000, 3 << 20]);
                let mut down = sizes.clone();
                down.reverse();
                down.extend([17, 16, 15, 1]);
                sizes.extend(down);
                for &new in &sizes {
                    let keep = size.min(new);
                    p = unsafe { $global.realloc(p, Layout::from_size_align(size, align).unwrap(), new) };
                    assert!(!p.is_null() && p as usize % align == 0);
                    for k in 0..keep {
                        assert_eq!(unsafe { *p.add(k) }, (k * 7) as u8 ^ (k >> 8) as u8, "size {size} -> {new}, byte {k}");
                    }
                    for k in keep..new {
                        unsafe { *p.add(k) = (k * 7) as u8 ^ (k >> 8) as u8 };
                    }
                    size = new;
                }
                unsafe { $global.dealloc(p, Layout::from_size_align(size, align).unwrap()) };
            }
            // And through Vec and String.
            let mut v: Vec<u32> = Vec::new();
            for i in 0..100_000u32 {
                v.push(i);
            }
            v.truncate(10);
            v.shrink_to_fit();
            assert_eq!(v, (0..10).collect::<Vec<_>>());
            let mut s = String::new();
            for i in 0..5000 {
                s.push_str(&i.to_string());
            }
            s.truncate(11);
            s.shrink_to_fit();
            assert_eq!(s, "01234567891");
        }
    };
}
