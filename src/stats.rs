//! Read-only u32 rank selection. All histograms live on the heap.
#![forbid(unsafe_code)]
/// Returns zero-based ranks in the requested order without changing the input.
/// One rank uses copy and select. Multiple ranks may use ordered indexing,
/// a heap histogram, selected buckets or ordinary sorting. Values can repeat.
/// For a small one-off query, benchmark copying and selecting directly.
///
/// # Panics
/// Panics if any rank is greater than or equal to the input length.
pub fn nth_many_u32(v: &[u32], ks: &[usize]) -> Vec<u32> {
    let n = v.len();
    assert!(ks.iter().all(|&k| k < n), "rank out of bounds");
    if ks.is_empty() {
        return Vec::new();
    }
    // One rank needs only one selection. Skip every histogram, range scan and sample.
    if let &[k] = ks {
        let mut copy = v.to_vec();
        return vec![*copy.select_nth_unstable(k).1];
    }
    if n <= 4096 {
        return resolve(v.to_vec(), ks);
    }

    if v.is_sorted() {
        return ks.iter().map(|&k| v[k]).collect();
    }
    if v.is_sorted_by(|a, b| a >= b) {
        return ks.iter().map(|&k| v[n - 1 - k]).collect();
    }
    let (lo, hi) = v
        .iter()
        .fold((u32::MAX, 0u32), |(a, b), &x| (a.min(x), b.max(x)));
    let span = hi - lo;
    if span < 65536 && (span as usize) < n && (span < 4096 || ks.len() >= 4) {
        return exact::<false>(v, ks, lo, span as usize + 1).unwrap();
    }
    // A handful of extreme values can hide a dense center. The sample only
    // decides whether to try the window. Every rank is checked against exact
    // counts below and above it before returning a result.
    let center = v[n / 2];
    if span >= 65536
        && v.iter()
            .step_by(n / 32)
            .take(32)
            .filter(|&&x| x.abs_diff(center) < 4096)
            .count()
            >= 24
    {
        let base = center.saturating_sub(4096).min(u32::MAX - 8191);
        if let Some(r) = exact::<true>(v, ks, base, 8192) {
            return r;
        }
        return resolve(v.to_vec(), ks);
    }

    let shift = (32 - span.leading_zeros()).saturating_sub(11);
    let bin = |x: u32| ((x - lo) >> shift) as usize;
    let mut h = vec![0usize; 2048];
    for &x in v {
        h[bin(x)] += 1
    }
    if shift == 0 {
        return prefix(&mut h, lo, ks);
    }
    for i in 1..h.len() {
        h[i] += h[i - 1]
    }
    let mut map = vec![usize::MAX; 2048];
    let mut groups: Vec<(Vec<u32>, Vec<usize>, Vec<usize>)> = Vec::new();
    for (j, &k) in ks.iter().enumerate() {
        let b = h.partition_point(|&x| x <= k);
        let start = if b == 0 { 0 } else { h[b - 1] };
        if map[b] == usize::MAX {
            map[b] = groups.len();
            groups.push((Vec::with_capacity(h[b] - start), Vec::new(), Vec::new()));
        }
        let g = &mut groups[map[b]];
        g.1.push(k - start);
        g.2.push(j);
    }
    for &x in v {
        let slot = map[bin(x)];
        if slot != usize::MAX {
            groups[slot].0.push(x)
        }
    }
    let mut ans = vec![0; ks.len()];
    for (vals, ranks, inds) in groups {
        let resolved = resolve(vals, &ranks);
        for (i, x) in inds.into_iter().zip(resolved) {
            ans[i] = x
        }
    }
    ans
}

fn prefix(h: &mut [usize], lo: u32, ks: &[usize]) -> Vec<u32> {
    for i in 1..h.len() {
        h[i] += h[i - 1]
    }
    ks.iter()
        .map(|&k| lo + h.partition_point(|&x| x <= k) as u32)
        .collect()
}

fn resolve(mut vals: Vec<u32>, ks: &[usize]) -> Vec<u32> {
    if ks.iter().all(|&k| k == ks[0]) {
        return vec![*vals.select_nth_unstable(ks[0]).1; ks.len()];
    }
    if ks.len() <= 3 {
        return ks.iter().map(|&k| *vals.select_nth_unstable(k).1).collect();
    }
    vals.sort_unstable();
    ks.iter().map(|&k| vals[k]).collect()
}

/// Returns the value at zero-based rank `k` without changing `v`.
///
/// # Panics
/// Panics if `k >= v.len()`.
pub fn nth_u32(v: &[u32], k: usize) -> u32 {
    nth_many_u32(v, &[k])[0]
}
/// Returns zero-based ranks in the requested order without changing the input.
/// Uses the same adaptive algorithm as [nth_many_u32], including exact
/// histogram counting for compact ranges at arbitrary offsets.
///
/// # Panics
/// Panics if any rank is greater than or equal to the input length.
///
/// ```
/// let times = [65536, 65535, 65534, 65537];
/// assert_eq!(zuse::stats::nth_many_clustered_u32(&times, &[3, 1]), [65537, 65535]);
/// ```
pub fn nth_many_clustered_u32(v: &[u32], ks: &[usize]) -> Vec<u32> {
    nth_many_u32(v, ks)
}
/// Selects ranks for values in `0..bound`. Dense ranges up to 2^20 bins use one
/// heap counter per value. Larger or sparse bounds use validated adaptive selection
/// to avoid allocating a histogram proportional to a sparse value range.
///
/// # Panics
/// Panics if any rank is out of range or any value is at least `bound`.
pub fn nth_many_bounded(v: &[u32], bound: u32, ks: &[usize]) -> Vec<u32> {
    assert!(ks.iter().all(|&k| k < v.len()), "rank out of bounds");
    if bound > (1 << 20) || bound as usize > v.len() || ks.is_empty() {
        assert!(v.iter().all(|&x| x < bound), "value out of bounds");
        return nth_many_u32(v, ks);
    }
    let mut h = vec![0usize; bound as usize];
    for &x in v {
        h[x as usize] += 1
    }
    prefix(&mut h, 0, ks)
}

fn exact<const CLIP: bool>(v: &[u32], ks: &[usize], lo: u32, size: usize) -> Option<Vec<u32>> {
    let mut h = vec![0usize; size * 4];
    let mut below = 0usize;
    let (chunks, tail) = v.as_chunks::<4>();
    for chunk in chunks {
        for j in 0..4 {
            let x = chunk[j];
            let idx = x.wrapping_sub(lo) as usize;
            if CLIP && idx >= size {
                below += usize::from(x < lo);
                continue;
            }
            h[j * size + idx] += 1;
        }
    }
    for &x in tail {
        let idx = x.wrapping_sub(lo) as usize;
        if CLIP && idx >= size {
            below += usize::from(x < lo);
            continue;
        }
        h[idx] += 1;
    }
    let mut acc = below;
    for i in 0..size {
        acc += h[i] + h[i + size] + h[i + 2 * size] + h[i + 3 * size];
        h[i] = acc;
    }
    if CLIP && ks.iter().any(|&k| k < below || k >= acc) {
        // The exact counts partition the sorted data into low tail,
        // central window and high tail. When tails are sparse, sort only
        // those values. Otherwise let the caller use ordinary selection.
        let inside = acc - below;
        let outside = v.len() - inside;
        if outside > v.len() / 4 {
            return None;
        }
        let mut tails = Vec::with_capacity(outside);
        tails.extend(
            v.iter()
                .copied()
                .filter(|&x| x.wrapping_sub(lo) as usize >= size),
        );
        tails.sort_unstable();
        return Some(
            ks.iter()
                .map(|&k| {
                    if k < below {
                        tails[k]
                    } else if k >= acc {
                        tails[k - inside]
                    } else {
                        lo + h[..size].partition_point(|&x| x <= k) as u32
                    }
                })
                .collect(),
        );
    }
    Some(
        ks.iter()
            .map(|&k| lo + h[..size].partition_point(|&x| x <= k) as u32)
            .collect(),
    )
}
