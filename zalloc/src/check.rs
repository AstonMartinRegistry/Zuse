//! A randomized checker for any [`GlobalAlloc`]: it allocates, reallocates and frees blocks of random sizes
//! and alignments, writes a pattern into each block, and checks the pattern, alignment, zeroing and that
//! live blocks never overlap. Tests run it against every allocator in this crate and against `System`.

use crate::prng::Rng;
use std::alloc::{GlobalAlloc, Layout};

/// A live block and the tag its bytes are filled from.
struct Live {
    ptr: *mut u8,
    layout: Layout,
    tag: u8,
}

#[inline]
fn pattern(tag: u8, i: usize) -> u8 {
    tag.wrapping_add((i as u8).wrapping_mul(31)) ^ (i >> 8) as u8
}

fn fill(ptr: *mut u8, len: usize, tag: u8) {
    for i in 0..len {
        // SAFETY: callers pass a live block valid for `len` bytes.
        unsafe { ptr.add(i).write(pattern(tag, i)) };
    }
}

fn verify(ptr: *const u8, len: usize, tag: u8, what: &str) {
    for i in 0..len {
        // SAFETY: callers pass a live block valid for `len` bytes.
        let got = unsafe { ptr.add(i).read() };
        assert_eq!(got, pattern(tag, i), "{what}: byte {i} of {len} corrupted");
    }
}

/// A random size: mostly small (the cached range), some medium, a few large.
pub fn random_size(rng: &mut Rng, allow_huge: bool) -> usize {
    match rng.below(100) {
        0..=59 => rng.range(1, 128),
        60..=84 => rng.range(129, 1024),
        85..=89 => [1023, 1024, 1025, 16, 17, 15][rng.below(6) as usize],
        90..=97 => rng.range(1025, 20_000),
        _ if allow_huge => rng.range(100_000, 2 << 20),
        _ => rng.range(16_383, 16_385),
    }
}

/// A random alignment up to 4096.
pub fn random_align(rng: &mut Rng) -> usize {
    match rng.below(100) {
        0..=79 => [1, 2, 4, 8, 16][rng.below(5) as usize],
        80..=94 => [32, 64, 128][rng.below(3) as usize],
        _ => [256, 1024, 4096][rng.below(3) as usize],
    }
}

/// Outcome counters of [`stress`].
#[derive(Debug, Default, Clone, Copy)]
pub struct Counts {
    pub allocs: usize,
    pub reallocs: usize,
    pub frees: usize,
}

/// Runs `ops` random operations against `a`, checking every block, and frees everything at the end.
///
/// # Safety
/// `a` must be a correct-to-call allocator (the checker obeys the `GlobalAlloc` contract itself).
pub unsafe fn stress<A: GlobalAlloc>(a: &A, seed: u64, ops: usize, max_live: usize, allow_huge: bool) -> Counts {
    let mut rng = Rng::new(seed);
    let mut live: Vec<Live> = Vec::with_capacity(max_live);
    let mut counts = Counts::default();
    for op in 0..ops {
        let choice = rng.below(100);
        if live.len() < max_live && (choice < 45 || live.is_empty()) {
            let size = random_size(&mut rng, allow_huge);
            let align = random_align(&mut rng);
            let layout = Layout::from_size_align(size, align).unwrap();
            let zeroed = rng.below(4) == 0;
            // SAFETY: nonzero size.
            let ptr = unsafe { if zeroed { a.alloc_zeroed(layout) } else { a.alloc(layout) } };
            assert!(!ptr.is_null(), "allocation of {layout:?} failed");
            assert_eq!(ptr as usize % align, 0, "misaligned block for {layout:?}");
            if zeroed {
                for i in 0..size {
                    // SAFETY: the block is valid for `size` bytes.
                    assert_eq!(unsafe { ptr.add(i).read() }, 0, "alloc_zeroed byte {i} of {layout:?} not zero");
                }
            }
            let tag = rng.next_u64() as u8;
            fill(ptr, size, tag);
            live.push(Live { ptr, layout, tag });
            counts.allocs += 1;
        } else if choice < 70 {
            let i = rng.below(live.len() as u64) as usize;
            let b = live.swap_remove(i);
            let new_size = match rng.below(3) {
                0 => (b.layout.size() / rng.range(2, 8)).max(1),
                1 => b.layout.size() + rng.range(1, 64),
                _ => random_size(&mut rng, allow_huge),
            };
            // SAFETY: `b` is live with `b.layout`, and `new_size` is nonzero and small enough.
            let ptr = unsafe { a.realloc(b.ptr, b.layout, new_size) };
            assert!(!ptr.is_null(), "realloc to {new_size} failed");
            assert_eq!(ptr as usize % b.layout.align(), 0, "realloc misaligned");
            verify(ptr, b.layout.size().min(new_size), b.tag, "realloc kept prefix");
            let layout = Layout::from_size_align(new_size, b.layout.align()).unwrap();
            fill(ptr, new_size, b.tag);
            live.push(Live { ptr, layout, tag: b.tag });
            counts.reallocs += 1;
        } else {
            let i = rng.below(live.len() as u64) as usize;
            let b = live.swap_remove(i);
            verify(b.ptr, b.layout.size(), b.tag, "free");
            // SAFETY: `b` is live with `b.layout`.
            unsafe { a.dealloc(b.ptr, b.layout) };
            counts.frees += 1;
        }
        if op % 997 == 0 {
            check_disjoint(&mut live);
        }
    }
    check_disjoint(&mut live);
    for b in live.drain(..) {
        verify(b.ptr, b.layout.size(), b.tag, "final free");
        // SAFETY: `b` is live with `b.layout`.
        unsafe { a.dealloc(b.ptr, b.layout) };
        counts.frees += 1;
    }
    counts
}

fn check_disjoint(live: &mut [Live]) {
    live.sort_unstable_by_key(|b| b.ptr as usize);
    for w in live.windows(2) {
        let end = w[0].ptr as usize + w[0].layout.size();
        assert!(end <= w[1].ptr as usize, "live blocks overlap: {:?}+{} and {:?}", w[0].ptr, w[0].layout.size(), w[1].ptr);
    }
    for b in live.iter() {
        verify(b.ptr, b.layout.size().min(64), b.tag, "live block");
    }
}
