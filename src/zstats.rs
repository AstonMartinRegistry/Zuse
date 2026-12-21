//! Exact nearest-rank percentiles with the shared adaptive u32 selector.
pub use crate::stats::nth_many_u32;

/// Return observed values in request order, retaining duplicates. P0 is the
/// minimum. For p > 0 the one-based rank is ceil(n*p/100). No interpolation.
/// Empty requests succeed. Invalid percentages or missing data return None.
///
/// ```
/// assert_eq!(zuse::zstats::percentiles(&[9, 1, 5, 7], &[95, 50]), Some(vec![9, 5]));
/// ```
pub fn percentiles(values: &[u32], ps: &[u8]) -> Option<Vec<u32>> {
    if ps.is_empty() {
        return Some(Vec::new());
    }
    if values.is_empty() || ps.iter().any(|&p| p > 100) {
        return None;
    }
    let n = values.len();
    let ranks: Vec<_> = ps.iter().map(|&p| rank(n, p)).collect();
    Some(nth_many_u32(values, &ranks))
}

fn rank(n: usize, p: u8) -> usize {
    let p = usize::from(p);
    // Split before multiplication so even the largest valid slice fits.
    ((n / 100) * p + ((n % 100) * p).div_ceil(100)).saturating_sub(1)
}

/// Return nearest-rank percentiles and original indices of the largest values.
/// Ties retain input order. The limit is clipped to the number of values.
/// Invalid percentiles and nonempty requests on empty data return None.
///
/// ```
/// let result = zuse::zstats::percentiles_with_top(&[4, 9, 9, 2], &[50, 100], 2);
/// assert_eq!(result, Some((vec![4, 9], vec![1, 2])));
/// ```
pub fn percentiles_with_top(
    values: &[u32],
    ps: &[u8],
    limit: usize,
) -> Option<(Vec<u32>, Vec<usize>)> {
    let n = values.len();
    let k = n.min(limit);
    if k == 0 {
        return Some((percentiles(values, ps)?, vec![]));
    }
    if ps.iter().any(|&p| p > 100) {
        return None;
    }
    let fallback = || {
        Some((
            percentiles(values, ps)?,
            crate::sort::page_by(values, 0, k, |a, b| b.cmp(a)),
        ))
    };
    if ps.is_empty() {
        return fallback();
    }
    // Pack descending value and ascending index into one sortable key.
    if n <= 64 {
        let mut keys = [0u64; 64];
        for (i, &v) in values.iter().enumerate() {
            keys[i] = (u64::from(!v) << 32) | i as u64;
        }
        keys[..n].sort_unstable();
        let qs = ps
            .iter()
            .map(|&p| !((keys[n - 1 - rank(n, p)] >> 32) as u32))
            .collect();
        let ids = keys[..k].iter().map(|&x| x as u32 as usize).collect();
        return Some((qs, ids));
    }
    if values.is_sorted_by(|a, b| a >= b) {
        return Some((
            ps.iter().map(|&p| values[n - 1 - rank(n, p)]).collect(),
            (0..k).collect(),
        ));
    }
    if values.is_sorted() {
        let mut ids = Vec::with_capacity(k);
        let mut end = n;
        while ids.len() < k {
            let mut start = end - 1;
            while start > 0 && values[start - 1] == values[end - 1] {
                start -= 1;
            }
            ids.extend((start..end).take(k - ids.len()));
            end = start;
        }
        return Some((ps.iter().map(|&p| values[rank(n, p)]).collect(), ids));
    }
    let (low, high) = values
        .iter()
        .fold((u32::MAX, 0u32), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    let span = high - low;
    if span >= 65536 || span as usize >= n {
        // Select only the shrinking suffix for ascending requests. Maintain a
        // small stable leaderboard to avoid allocating an index for every row.
        if k <= 16 && ps.len() <= 4 && ps.is_sorted() {
            let mut buf = values.to_vec();
            let mut start = 0;
            let qs = ps
                .iter()
                .map(|&p| {
                    let idx = rank(n, p);
                    if idx >= start {
                        buf[start..].select_nth_unstable(idx - start);
                        start = idx + 1;
                    }
                    buf[idx]
                })
                .collect();
            let mut ids: Vec<usize> = (0..k).collect();
            ids.sort_unstable_by_key(|&i| (std::cmp::Reverse(values[i]), i));
            let mut threshold = values[ids[k - 1]];
            for (i, &x) in values.iter().enumerate().skip(k) {
                if x > threshold {
                    let pos = ids.partition_point(|&j| values[j] >= x);
                    ids.copy_within(pos..k - 1, pos + 1);
                    ids[pos] = i;
                    threshold = values[ids[k - 1]];
                }
            }
            return Some((qs, ids));
        }
        return fallback();
    }
    let mut offsets = vec![0usize; span as usize + 1];
    for &x in values {
        offsets[(x - low) as usize] += 1;
    }
    // Before scattering, offsets[b] counts items strictly greater than bin b.
    // This one table answers the ranks and provides stable output positions.
    let mut above = 0;
    for slot in offsets.iter_mut().rev() {
        let count = *slot;
        *slot = above;
        above += count;
    }
    let at = |i| low + offsets.partition_point(|&start| start > i) as u32;
    let qs = ps.iter().map(|&p| at(n - 1 - rank(n, p))).collect();
    let cutoff = at(k - 1);
    let mut ids = vec![0; k];
    let mut remaining = k;
    for (i, &v) in values.iter().enumerate() {
        if v >= cutoff {
            let next = &mut offsets[(v - low) as usize];
            if *next < k {
                ids[*next] = i;
                *next += 1;
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
    }
    Some((qs, ids))
}
