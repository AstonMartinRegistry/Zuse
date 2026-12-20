//! Length-limited Huffman code lengths by package-merge, and canonical codes.
//!
//! # Method
//!
//! Package-merge (Larmore & Hirschberg, 1990) gives an *optimal* prefix code
//! under the constraint that no code is longer than `limit` bits. It is the
//! coin-collector formulation:
//!
//! 1. Let `leaves` be the used symbols sorted by ascending frequency.
//! 2. Start with `list = leaves` (this is the deepest level, `limit`).
//! 3. Repeat `limit - 1` times: pair adjacent items of `list` into "packages"
//!    (weight = sum, dropping an odd last item), then
//!    `list = merge(leaves, packages)` by weight.
//! 4. Take the first `2n - 2` items of the final list. A symbol's code length
//!    is the number of times its leaf occurs inside those items.
//!
//! Each item here carries a per-symbol occurrence count, which is O(n^2 L)
//! work in the worst case (256 * 512 * 11 byte adds, ~1.4M) — negligible next
//! to compressing any real input, and much simpler to get right than the
//! boundary/lazy variants.
//!
//! Special cases: no used symbols gives all-zero lengths; one used symbol gets
//! length 1 (as DEFLATE does), which makes the code "lone" rather than
//! complete. For n >= 2, package-merge always yields a complete code
//! (Kraft sum exactly 1).

/// Longest code length this crate supports anywhere.
pub const MAX_LIMIT: u8 = 12;

#[derive(Clone)]
struct Item {
    weight: u64,
    /// Occurrences of each leaf (indexed by position in `leaves`).
    counts: Vec<u8>,
}

/// Optimal code lengths for `freqs` with no length above `limit`.
///
/// Panics if `limit` is 0, above [`MAX_LIMIT`], or too small for the number of
/// used symbols (`2^limit < used`).
pub fn limited_lengths(freqs: &[u64; 256], limit: u8) -> [u8; 256] {
    assert!(limit >= 1 && limit <= MAX_LIMIT, "limit out of range");
    let mut leaves: Vec<(u64, usize)> = freqs
        .iter()
        .enumerate()
        .filter(|&(_, &f)| f > 0)
        .map(|(s, &f)| (f, s))
        .collect();
    let mut lengths = [0u8; 256];
    let n = leaves.len();
    if n == 0 {
        return lengths;
    }
    if n == 1 {
        lengths[leaves[0].1] = 1;
        return lengths;
    }
    assert!(n <= 1usize << limit, "limit too small for alphabet");
    // Stable order: by frequency then symbol, so results are deterministic.
    leaves.sort_unstable();

    let leaf_items: Vec<Item> = (0..n)
        .map(|i| {
            let mut counts = vec![0u8; n];
            counts[i] = 1;
            Item { weight: leaves[i].0, counts }
        })
        .collect();

    let mut list = leaf_items.clone();
    for _ in 1..limit {
        let mut packages = Vec::with_capacity(list.len() / 2);
        for pair in list.chunks_exact(2) {
            let mut counts = pair[0].counts.clone();
            for (c, d) in counts.iter_mut().zip(&pair[1].counts) {
                *c += *d;
            }
            packages.push(Item { weight: pair[0].weight + pair[1].weight, counts });
        }
        // Merge leaves and packages by weight (leaves first on ties).
        let mut merged = Vec::with_capacity(n + packages.len());
        let (mut i, mut j) = (0, 0);
        while i < n || j < packages.len() {
            if j >= packages.len() || (i < n && leaf_items[i].weight <= packages[j].weight) {
                merged.push(leaf_items[i].clone());
                i += 1;
            } else {
                merged.push(packages[j].clone());
                j += 1;
            }
        }
        list = merged;
    }

    let mut per_leaf = vec![0u32; n];
    for item in &list[..2 * n - 2] {
        for (p, &c) in per_leaf.iter_mut().zip(&item.counts) {
            *p += c as u32;
        }
    }
    for (i, &(_, s)) in leaves.iter().enumerate() {
        debug_assert!(per_leaf[i] >= 1 && per_leaf[i] <= limit as u32);
        lengths[s] = per_leaf[i] as u8;
    }
    lengths
}

/// Kraft sum scaled by 2^MAX_LIMIT: equal to `1 << MAX_LIMIT` for a complete
/// code whose lengths are all in `1..=MAX_LIMIT`.
///
/// Never panics. A length above [`MAX_LIMIT`] contributes
/// `floor(2^(MAX_LIMIT - l)) = 0`, so the result is a lower bound on the true
/// sum and never exceeds `256 << (MAX_LIMIT - 1)`. Callers that need
/// exactness must range-check lengths first (as [`canonical_codes`] and the
/// decoders do); use [`max_length`] for that.
pub fn kraft(lengths: &[u8; 256]) -> u64 {
    lengths
        .iter()
        .filter(|&&l| l > 0 && l <= MAX_LIMIT)
        .map(|&l| 1u64 << (MAX_LIMIT - l))
        .sum()
}

/// The longest code length present (0 for an empty code).
pub fn max_length(lengths: &[u8; 256]) -> u8 {
    lengths.iter().copied().max().unwrap_or(0)
}

/// Canonical (DEFLATE-order) codes for `lengths`, *bit-reversed* so that they
/// can be written LSB-first and looked up directly by the low bits of the
/// bit buffer. Returns `None` if a length exceeds [`MAX_LIMIT`] or the code
/// is over-subscribed.
pub fn canonical_codes(lengths: &[u8; 256]) -> Option<[u16; 256]> {
    let mut bl_count = [0u32; MAX_LIMIT as usize + 1];
    for &l in lengths.iter() {
        if l > MAX_LIMIT {
            return None;
        }
        bl_count[l as usize] += 1;
    }
    bl_count[0] = 0;
    if kraft(lengths) > 1 << MAX_LIMIT {
        return None;
    }
    let mut next_code = [0u32; MAX_LIMIT as usize + 2];
    let mut code = 0u32;
    for bits in 1..=MAX_LIMIT as usize {
        code = (code + bl_count[bits - 1]) << 1;
        next_code[bits] = code;
    }
    let mut codes = [0u16; 256];
    for s in 0..256 {
        let l = lengths[s] as u32;
        if l != 0 {
            let c = next_code[l as usize];
            next_code[l as usize] += 1;
            codes[s] = (c.reverse_bits() >> (32 - l)) as u16;
        }
    }
    Some(codes)
}
