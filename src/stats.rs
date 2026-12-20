//! Non-mutating rank selection with an adaptive histogram.

/// Values of ranks `ks` (each < v.len()), in the order given.
/// Pass 1: OR of (x ^ x0) finds the highest varying bit; pass 2: 2048-bucket histogram of the 11 bits below
/// it (L1-resident); pass 3: copy only the elements of the buckets holding the wanted ranks and
/// `select_nth_unstable` within them.
pub fn nth_many_u32(v: &[u32], ks: &[usize]) -> Vec<u32> {
    let n = v.len();
    assert!(ks.iter().all(|&k| k < n), "rank out of bounds");
    if ks.is_empty() {
        return Vec::new();
    }
    if n <= 4096 && ks.len() > 8 {
        return sorted_ranks(v, ks);
    }
    if n <= 4096 {
        let mut c = v.to_vec();
        return ks.iter().map(|&k| *c.select_nth_unstable(k).1).collect();
    }
    let x0 = v[0];
    let diff = v.iter().fold(0u32, |a, &x| a | (x ^ x0));
    if diff == 0 {
        return vec![x0; ks.len()];
    }
    let top = 32 - diff.leading_zeros(); // varying bits are below `top`
    let shift = top.saturating_sub(11);
    const NB: usize = 2048;
    // Split frequent updates across independent counters on long, narrow input.
    // The length bound guarantees even the final prefix sum fits in u32.
    if shift == 0 && (16384..=u32::MAX as usize).contains(&n) {
        return narrow::<false>(v, ks, x0 & !2047);
    }
    // A single outlier can otherwise force repeated selection in a hot bucket.
    // Only build a larger exact histogram when its size is bounded by n.
    if (12..=16).contains(&top) && n >= (1usize << top) && ks.len() >= 4 {
        let mask = (1u32 << top) - 1;
        let mut bins = vec![0usize; mask as usize + 1];
        for &x in v {
            bins[(x & mask) as usize] += 1;
        }
        for i in 1..bins.len() {
            bins[i] += bins[i - 1];
        }
        return ks
            .iter()
            .map(|&k| (x0 & !mask) | bins.partition_point(|&c| c <= k) as u32)
            .collect();
    }
    let mut h = [0usize; NB];
    let bk = |x: u32| ((x >> shift) as usize) & (NB - 1);
    for &x in v {
        h[bk(x)] += 1;
    }
    // With no low bits left each bucket is an exact value. Reuse
    // the histogram to answer every rank without rescanning the input.
    if shift == 0 {
        for i in 1..NB {
            h[i] += h[i - 1];
        }
        let prefix = x0 & !((NB - 1) as u32);
        return ks
            .iter()
            .map(|&k| prefix | h.partition_point(|&c| c <= k) as u32)
            .collect();
    }
    // bucket and in-bucket rank of every k
    let mut slot_of = [u8::MAX; NB];
    let mut slots: Vec<(usize, Vec<u32>)> = Vec::new(); // (bucket, elements)
    let mut want: Vec<(usize, usize)> = Vec::with_capacity(ks.len()); // (slot, rank in bucket)
    for &k in ks {
        let (mut acc, mut b) = (0usize, 0usize);
        while acc + h[b] <= k {
            acc += h[b];
            b += 1;
        }
        if slot_of[b] == u8::MAX {
            if slots.len() >= 254 {
                drop(slots);
                return sorted_ranks(v, ks);
            }
            slot_of[b] = slots.len() as u8;
            slots.push((b, Vec::with_capacity(h[b])));
        }
        want.push((slot_of[b] as usize, k - acc));
    }
    if slots.len() == 1 {
        let b = slots[0].0;
        let e = &mut slots[0].1;
        e.extend(v.iter().copied().filter(|&x| bk(x) == b));
    } else {
        for &x in v {
            let s = slot_of[bk(x)];
            if s != u8::MAX {
                slots[s as usize].1.push(x);
            }
        }
    }
    want.iter()
        .map(|&(s, r)| *slots[s].1.select_nth_unstable(r).1)
        .collect()
}

/// Value of rank `k` (as `select_nth_unstable(k)` would place it), without mutating `v`.
pub fn nth_u32(v: &[u32], k: usize) -> u32 {
    nth_many_u32(v, &[k])[0]
}

/// Bounded-histogram select for data known to lie in `0..bound` (small bound, e.g. prices in cents < 2^20):
/// one counting pass. Panics if a value is >= bound.
pub fn nth_many_bounded(v: &[u32], bound: u32, ks: &[usize]) -> Vec<u32> {
    let mut h = vec![0usize; bound as usize];
    for &x in v {
        h[x as usize] += 1;
    }
    let mut idx: Vec<(usize, usize)> = ks
        .iter()
        .copied()
        .enumerate()
        .map(|(i, k)| (k, i))
        .collect();
    idx.sort_unstable();
    let mut out = vec![0u32; ks.len()];
    let (mut acc, mut b) = (0usize, 0usize);
    for (k, i) in idx {
        assert!(k < v.len());
        while acc + h[b] <= k {
            acc += h[b];
            b += 1;
        }
        out[i] = b as u32;
    }
    out
}

fn sorted_ranks(v: &[u32], ks: &[usize]) -> Vec<u32> {
    let mut c = v.to_vec();
    c.sort_unstable();
    ks.iter().map(|&k| c[k]).collect()
}

// Four 8 KiB lanes avoid serial updates on repeated keys.
#[inline(never)]
fn narrow<const OFFSET: bool>(v: &[u32], ks: &[usize], first: u32) -> Vec<u32> {
    let bucket = |x: u32| if OFFSET { x - first } else { x & 2047 };
    let mut h = [[0u32; 2048]; 4];
    let (chunks, rest) = v.as_chunks::<4>();
    for c in chunks {
        for i in 0..4 {
            h[i][bucket(c[i]) as usize] += 1;
        }
    }
    for x in rest {
        h[0][bucket(*x) as usize] += 1;
    }
    let mut total = 0;
    for b in 0..2048 {
        total += h[0][b] + h[1][b] + h[2][b] + h[3][b];
        h[0][b] = total;
    }
    ks.iter()
        .map(|&k| first + h[0].partition_point(|&c| c <= k as u32) as u32)
        .collect()
}

/// Rank queries for tightly clustered values at arbitrary offsets, such as
/// timestamps spanning at most 2,047 ticks. Uses a range check on the entire
/// input before indexing. Wider inputs fall back to [nth_many_u32].
/// The extra scan can be slower for general data. Ranks are zero-based.
///
/// ```
/// let times = [65536, 65535, 65534, 65537];
/// assert_eq!(zuse::stats::nth_many_clustered_u32(&times, &[3, 1]), [65537, 65535]);
/// ```
pub fn nth_many_clustered_u32(v: &[u32], ks: &[usize]) -> Vec<u32> {
    if (16384..=u32::MAX as usize).contains(&v.len())
        && !ks.is_empty()
        && v[1..17].iter().any(|&x| (x ^ v[0]) >= 2048)
        && v[1..17].iter().all(|&x| x.abs_diff(v[0]) < 2048)
    {
        let (lo, hi) = v
            .iter()
            .fold((u32::MAX, 0u32), |(lo, hi), &x| (lo.min(x), hi.max(x)));
        if hi - lo < 2048 {
            assert!(ks.iter().all(|&k| k < v.len()), "rank out of bounds");
            return narrow::<true>(v, ks, lo);
        }
    }
    nth_many_u32(v, ks)
}
