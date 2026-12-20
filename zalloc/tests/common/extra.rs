//! More tests for any global allocator: every size class boundary x every alignment, zeroing after reuse,
//! thread churn with a memory bound, producers that exit before their blocks are freed, and pages that fill
//! on one thread and are emptied by another.

#[macro_export]
macro_rules! extra_suite {
    ($global:ident) => {
        mod extra {
            #[allow(unused_imports)]
            use super::$global;
            #[allow(unused_imports)]
            use std::alloc::{GlobalAlloc, Layout};
            use std::thread;
            use zalloc::prng::Rng;
            use zalloc::workloads;

            fn sizes() -> Vec<usize> {
                let mut v: Vec<usize> = (1..=4096).collect();
                for &b in zalloc::sizes::BLOCK_SIZE.iter() {
                    let b = b as usize;
                    v.extend([b - 1, b, b + 1]);
                }
                v.extend([131_071, 131_072, 131_073, 200_000, 1 << 20, (2 << 20) - 1, 2 << 20, (2 << 20) + 1]);
                v.sort_unstable();
                v.dedup();
                v
            }

            /// Every size up to 4 KiB and around every class boundary up to 2 MiB, with every alignment
            /// 1..=4096, through alloc and alloc_zeroed; a window of live blocks must never overlap.
            #[test]
            fn all_sizes_by_all_alignments() {
                let sizes = sizes();
                let mut live: Vec<(*mut u8, Layout)> = Vec::new();
                let mut align = 1;
                while align <= 4096 {
                    for (k, &size) in sizes.iter().enumerate() {
                        let l = Layout::from_size_align(size, align).unwrap();
                        unsafe {
                            let zero = k % 2 == 0;
                            let p = if zero { $global.alloc_zeroed(l) } else { $global.alloc(l) };
                            assert!(!p.is_null(), "{l:?}");
                            assert_eq!(p as usize % align, 0, "{l:?}");
                            if zero {
                                let step = if size > 65536 { 997 } else { 1 };
                                for i in (0..size).step_by(step) {
                                    assert_eq!(*p.add(i), 0, "{l:?} byte {i}");
                                }
                                assert_eq!(*p.add(size - 1), 0);
                            }
                            *p = 0xA1;
                            *p.add(size - 1) = 0xB2;
                            live.push((p, l));
                        }
                        if live.len() > 48 {
                            live.sort_unstable_by_key(|x| x.0 as usize);
                            for w in live.windows(2) {
                                assert!(w[0].0 as usize + w[0].1.size() <= w[1].0 as usize, "overlap");
                            }
                            for (p, l) in live.drain(..) {
                                unsafe {
                                    assert_eq!(*p, if l.size() == 1 { 0xB2 } else { 0xA1 });
                                    assert_eq!(*p.add(l.size() - 1), 0xB2);
                                    $global.dealloc(p, l);
                                }
                            }
                        }
                    }
                    align *= 2;
                }
                for (p, l) in live {
                    unsafe { $global.dealloc(p, l) };
                }
            }

            /// Blocks are dirtied and freed, then the same sizes are requested zeroed.
            #[test]
            fn alloc_zeroed_after_reuse() {
                for round in 0..3 {
                    let sizes: Vec<usize> = (0..3000).map(|i| 1 + (i * 37 + round * 11) % 70_000).collect();
                    let ls: Vec<Layout> = sizes.iter().map(|&s| Layout::from_size_align(s, 8 << (s % 3)).unwrap()).collect();
                    let ps: Vec<*mut u8> = ls.iter().map(|&l| unsafe {
                        let p = $global.alloc(l);
                        std::ptr::write_bytes(p, 0xFF, l.size());
                        p
                    }).collect();
                    for (&p, &l) in ps.iter().zip(&ls) {
                        unsafe { $global.dealloc(p, l) };
                    }
                    for &l in &ls {
                        unsafe {
                            let p = $global.alloc_zeroed(l);
                            assert!(std::slice::from_raw_parts(p, l.size()).iter().all(|&b| b == 0), "{l:?}");
                            std::ptr::write_bytes(p, 0xEE, l.size());
                            $global.dealloc(p, l);
                        }
                    }
                }
            }

            /// Hundreds of short threads; memory must not grow with the number of threads.
            pub fn thread_churn_hundreds_bounded() {
                let one_round = |seed: u64| {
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
                };
                one_round(1);
                let after_first = workloads::rss_kb();
                for r in 2..5 {
                    one_round(r);
                }
                let after = workloads::rss_kb();
                // 600 more threads must not have kept their memory.
                eprintln!("thread churn: RSS after 200 threads {after_first} KiB, after 800 {after} KiB");
                assert!(after < after_first + 48 * 1024, "RSS grew from {after_first} KiB to {after} KiB");
            }

            /// A producer fills pages and exits; the main thread frees everything afterwards. Repeated, the
            /// abandoned memory must be reused or returned.
            pub fn producer_exits_before_frees() {
                let mut base = 0;
                for round in 0..30 {
                    let blocks: Vec<Vec<u64>> = thread::spawn(move || {
                        (0..20_000u64).map(|i| vec![i ^ round; 1 + (i as usize % 40)]).collect()
                    })
                    .join()
                    .unwrap();
                    for (i, b) in blocks.iter().enumerate() {
                        assert_eq!(b.len(), 1 + i % 40);
                        assert!(b.iter().all(|&x| x == i as u64 ^ round));
                    }
                    drop(blocks);
                    if round == 5 {
                        base = workloads::rss_kb();
                    }
                }
                let now = workloads::rss_kb();
                eprintln!("producer exits: RSS at round 5 {base} KiB, at round 30 {now} KiB");
                assert!(now < base + 32 * 1024, "RSS grew from {base} KiB to {now} KiB");
            }

            /// Thread A fills pages (so they go to its full list); thread B frees all of it; A allocates again
            /// and must reuse the freed pages rather than grow.
            pub fn full_pages_emptied_by_other_thread_are_reused() {
                use std::sync::mpsc;
                let (to_b, b_rx) = mpsc::channel::<Vec<Box<[u8; 48]>>>();
                let (to_a, a_rx) = mpsc::channel::<()>();
                let b = thread::spawn(move || {
                    for v in b_rx {
                        for x in &v {
                            assert!(x.iter().all(|&y| y == x[0]));
                        }
                        drop(v);
                        to_a.send(()).unwrap();
                    }
                });
                let mut base = 0;
                for round in 0..40u8 {
                    let v: Vec<Box<[u8; 48]>> = (0..50_000).map(|_| Box::new([round; 48])).collect();
                    to_b.send(v).unwrap();
                    a_rx.recv().unwrap();
                    if round == 5 {
                        base = workloads::rss_kb();
                    }
                }
                drop(to_b);
                b.join().unwrap();
                let now = workloads::rss_kb();
                eprintln!("full pages emptied remotely: RSS at round 5 {base} KiB, at round 40 {now} KiB");
                assert!(now < base + 16 * 1024, "RSS grew from {base} KiB to {now} KiB");
            }

            /// Vec and String growth through realloc keep their contents across every class and into large.
            #[test]
            fn growing_buffers_keep_contents() {
                let mut v: Vec<u8> = Vec::new();
                for i in 0..3_000_000usize {
                    v.push((i % 253) as u8);
                }
                assert!(v.iter().enumerate().all(|(i, &b)| b == (i % 253) as u8));
                let mut s = String::new();
                let mut n = 0usize;
                while s.len() < 300_000 {
                    s.push_str(&n.to_string());
                    n += 1;
                }
                let expect: String = (0..n).map(|k| k.to_string()).collect();
                assert_eq!(s, expect);
                // Shrink in steps back down through every boundary.
                while v.len() > 1 {
                    let len = v.len() / 3;
                    v.truncate(len);
                    v.shrink_to_fit();
                    assert!(v.iter().enumerate().all(|(i, &b)| b == (i % 253) as u8));
                }
            }

            /// The memory-bounded tests, run one after another so RSS is not polluted by parallel tests.
            /// Only the dedicated `rss_*` test binaries call this, each as its only test.
            #[allow(dead_code)]
            pub fn rss_bounded_serial() {
                let t = std::time::Instant::now();
                thread_churn_hundreds_bounded();
                full_pages_emptied_by_other_thread_are_reused();
                producer_exits_before_frees();
                eprintln!("rss tests done in {:?}, final RSS {} KiB", t.elapsed(), workloads::rss_kb());
            }

            #[cfg(feature = "bench")]
            #[test]
            fn web_workloads_match_system_exactly() {
                assert_eq!(workloads::web_checksums(workloads::TEST), super::WEB_GOLDEN);
            }
        }
    };
}
