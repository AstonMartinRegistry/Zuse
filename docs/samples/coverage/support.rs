use std::{
    alloc::{GlobalAlloc, Layout},
    hint::black_box as bb,
    time::Instant,
};
use zalloc::sizes::{MAX_CLASS_SIZE, block_size, class_of, class_of_slow};
fn cost<T>(name: &str, count: usize, f: impl Fn(usize) -> T) {
    for r in 0..13 {
        let now = Instant::now();
        for i in 0..count {
            bb(f(bb(i)));
        }
        if r > 0 {
            println!("{name},{r},{count},{}", now.elapsed().as_nanos());
        }
    }
}
fn main() {
    for n in 0..=MAX_CLASS_SIZE {
        assert_eq!(class_of(n), class_of_slow(n));
        assert!(block_size(class_of(n)) >= n);
    }
    let live: Vec<_> = (1..=80)
        .map(|i| {
            let l = Layout::from_size_align(64 * i, 16).unwrap();
            // SAFETY: All live allocations are nonempty and use their original layout.
            let p = unsafe { zalloc::ZAlloc.alloc(l) };
            assert!(!p.is_null());
            assert!(unsafe { zalloc::usable_size(p, l) } >= l.size());
            (p, l)
        })
        .collect();
    assert!(zalloc::thread_has_heap());
    assert!(zalloc::census().iter().map(|c| c.2).sum::<usize>() >= 80);
    assert!(zalloc::stats().segments_mapped > 0);
    cost("class", 200000, |i| class_of(i % MAX_CLASS_SIZE));
    cost("linear", 200000, |i| class_of_slow(i % MAX_CLASS_SIZE));
    cost("block", 200000, |i| block_size(i % zalloc::sizes::NCLASS));
    cost("stats", 100000, |_| zalloc::stats());
    cost("thread", 200000, |_| zalloc::thread_has_heap());
    cost("census", 5000, |_| zalloc::census());
    cost("usable", 200000, |i| {
        let (p, l) = live[i % live.len()];
        unsafe { zalloc::usable_size(p, l) }
    });
    for (p, l) in live {
        unsafe { zalloc::ZAlloc.dealloc(p, l) }
    }
}
