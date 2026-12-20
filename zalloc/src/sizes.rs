//! Size classes.
//!
//! Dense where Rust web code allocates: 8-byte steps up to 64 (so a 24-byte `Box` stays 24 bytes), 16-byte
//! steps up to 512 (short `String`s, small `Vec`s, `serde_json` nodes), then 8 classes per doubling up to
//! 8 KiB (request/response buffers) and 4 per doubling up to 128 KiB (I/O buffers). Every power of two is
//! a class, so `Vec`/`String` doubling never wastes a class step.
//!
//! Classes up to [`SMALL_MAX`] live in 64 KiB pages, larger ones in 512 KiB pages. Above
//! [`MAX_CLASS_SIZE`] blocks are mapped on their own (`large.rs`).

pub const NCLASS: usize = 84;
pub const MAX_CLASS_SIZE: usize = 131072;
pub const SMALL_MAX: usize = 8192;

/// Classes up to 1 KiB may be kept in a thread's recent bins (`heap.rs`).
pub const RECENT_BINS: usize = 44;

const fn compute_block_size(c: usize) -> usize {
    if c < 8 {
        8 * (c + 1)
    } else if c < 36 {
        64 + 16 * (c - 7)
    } else if c < 68 {
        let k = c - 36;
        (512 << (k / 8)) + (k % 8 + 1) * (64 << (k / 8))
    } else {
        let k = c - 68;
        (8192 << (k / 4)) + (k % 4 + 1) * (2048 << (k / 4))
    }
}

const fn make_sizes() -> [u32; NCLASS] {
    let mut t = [0u32; NCLASS];
    let mut c = 0;
    while c < NCLASS {
        t[c] = compute_block_size(c) as u32;
        c += 1;
    }
    t
}

pub static BLOCK_SIZE: [u32; NCLASS] = make_sizes();

/// The smallest class that holds `s`, by search (used to build the table and by tests).
pub const fn class_of_slow(s: usize) -> usize {
    // Size 0 takes the 16-byte class, so it is 16-aligned for every align <= 16 (review F3); free: a table entry.
    let s = if s == 0 { 16 } else { s };
    let mut c = 0;
    while c < NCLASS - 1 && compute_block_size(c) < s {
        c += 1;
    }
    c
}

const fn make_table() -> [u8; 129] {
    let mut t = [0u8; 129];
    let mut w = 0;
    while w <= 128 {
        t[w] = class_of_slow(w * 8) as u8;
        w += 1;
    }
    t
}

/// For sizes up to 1024, indexed by `(size + 7) / 8`. All classes there are multiples of 8, so a size and
/// its rounding up to 8 share a class.
static SMALL_TABLE: [u8; 129] = make_table();

/// The class of a size in `0..=MAX_CLASS_SIZE`.
#[inline(always)]
pub fn class_of(s: usize) -> usize {
    debug_assert!(s <= MAX_CLASS_SIZE);
    if s <= 1024 {
        SMALL_TABLE[(s + 7) >> 3] as usize
    } else {
        class_of_large(s)
    }
}

#[inline]
fn class_of_large(s: usize) -> usize {
    let b = (usize::BITS - 1 - (s - 1).leading_zeros()) as usize; // s in (2^b, 2^(b+1)]
    if s <= SMALL_MAX {
        36 + (b - 9) * 8 + ((s - 1) >> (b - 3)) - 8
    } else {
        68 + (b - 13) * 4 + ((s - 1) >> (b - 2)) - 4
    }
}

#[inline(always)]
pub fn block_size(c: usize) -> usize {
    BLOCK_SIZE[c] as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_are_tight_and_ordered() {
        assert_eq!(block_size(0), 8);
        assert_eq!(block_size(2), 24);
        assert_eq!(block_size(NCLASS - 1), MAX_CLASS_SIZE);
        assert_eq!(block_size(RECENT_BINS - 1), 1024);
        assert_eq!(block_size(67), SMALL_MAX);
        for c in 1..NCLASS {
            assert!(block_size(c) > block_size(c - 1));
            assert_eq!(block_size(c) % 8, 0);
            if block_size(c) > 64 {
                assert_eq!(block_size(c) % 16, 0);
            }
        }
        for s in 0..=MAX_CLASS_SIZE {
            let c = class_of(s);
            assert_eq!(c, class_of_slow(s), "size {s}");
            assert!(block_size(c) >= s);
            assert!(s == 0 || c == 0 || block_size(c - 1) < s);
            if s == 0 {
                assert_eq!(block_size(c), 16);
            }
        }
        let mut p = 8;
        while p <= MAX_CLASS_SIZE {
            assert_eq!(block_size(class_of(p)), p, "powers of two are exact");
            p *= 2;
        }
    }
}
