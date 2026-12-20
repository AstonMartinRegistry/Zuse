//! Stable sorting for compact integer keys.

/// Sort by a u64 key, preserving the input order of ties. For 512 or more elements, evaluates each key
/// once before moving any elements. Uses two arrays of (key, index) pairs.
/// For small inputs, use the standard library's cached sort.
pub fn by_u64<T>(v: &mut [T], mut key: impl FnMut(&T) -> u64) {
    let n = v.len();
    if n < 512 {
        v.sort_by_cached_key(key);
        return;
    }
    let mut entries = Vec::with_capacity(n);
    let mut diff = 0;
    let mut prev = 0;
    let mut ordered = true;
    for (i, value) in v.iter().enumerate() {
        let k = key(value);
        if i != 0 {
            diff |= k ^ prev;
            ordered &= k >= prev;
        }
        entries.push((k, i));
        prev = k;
    }
    if ordered {
        return;
    }
    let mut tmp = vec![(0u64, 0usize); n];
    while diff != 0 {
        let shift = diff.trailing_zeros() & !7;
        diff &= !(255u64 << shift);
        let digit = |x: u64| ((x >> shift) & 255) as usize;
        let mut offsets = [0usize; 256];
        for &(k, _) in &entries {
            offsets[digit(k)] += 1;
        }
        let mut start = 0;
        for count in &mut offsets {
            let next = start + *count;
            *count = start;
            start = next;
        }
        for &pair in &entries {
            let dst = &mut offsets[digit(pair.0)];
            tmp[*dst] = pair;
            *dst += 1;
        }
        std::mem::swap(&mut entries, &mut tmp);
    }
    // Consume destination-to-source cycles, marking completed positions fixed.
    for start in 0..n {
        let mut i = start;
        loop {
            let src = std::mem::replace(&mut entries[i].1, i);
            if src == start {
                break;
            }
            v.swap(i, src);
            i = src;
        }
    }
}

/// Stable variant for small Copy records with few varying key bytes.
/// Each key is computed once for slices of at least 512 elements.
/// Stores keys separately and allocates scratch only for multi-byte keys.
pub fn copy_by_u64<T: Copy>(v: &mut [T], mut key: impl FnMut(&T) -> u64) {
    if v.len() < 512 {
        v.sort_by_cached_key(key);
        return;
    }
    let mut keys: Vec<_> = v.iter().map(&mut key).collect();
    let first = keys[0];
    let mut diff = keys.iter().fold(0, |d, x| d | (first ^ x));
    if diff == 0 {
        return;
    }
    let mut tmp = v.to_vec();
    let mut scratch = Vec::new();
    let mut src = &mut tmp[..];
    let mut dst = &mut v[..];
    // Use parity to land the final pass in v, even for sparse masks.
    let live = diff.to_ne_bytes().iter().filter(|&&x| x != 0).count();
    if live % 2 == 0 {
        std::mem::swap(&mut src, &mut dst);
    }
    if live > 1 {
        scratch.resize(keys.len(), 0);
    }
    while diff != 0 {
        let shift = diff.trailing_zeros() & !7;
        diff &= !(255u64 << shift);
        let digit = |x: u64| ((x >> shift) & 255) as usize;
        let mut offsets = [0usize; 256];
        for &k in &keys {
            offsets[digit(k)] += 1;
        }
        let mut start = 0;
        for count in &mut offsets {
            let next = start + *count;
            *count = start;
            start = next;
        }
        if diff == 0 {
            for (&k, &x) in keys.iter().zip(src.iter()) {
                let pos = &mut offsets[digit(k)];
                dst[*pos] = x;
                *pos += 1;
            }
            break;
        }
        for (&k, &x) in keys.iter().zip(src.iter()) {
            let pos = &mut offsets[digit(k)];
            dst[*pos] = x;
            scratch[*pos] = k;
            *pos += 1;
        }
        std::mem::swap(&mut keys, &mut scratch);
        std::mem::swap(&mut src, &mut dst);
    }
}

/// Return the original indices of a stable sorted window without moving rows.
/// The offset counts rows, starting at zero. The result is clipped to the input.
/// Equal keys retain input order. For a small page, this uses O(n) index storage
/// and O(n + limit * log(limit)) comparisons. Use a consistent total order.
///
/// ```
/// let totals = [20, 10, 20, 30];
/// assert_eq!(zuse::sort::page_by(&totals, 1, 2, Ord::cmp), [0, 2]);
/// ```
pub fn page_by<T>(
    rows: &[T],
    offset: usize,
    limit: usize,
    mut compare: impl FnMut(&T, &T) -> std::cmp::Ordering,
) -> Vec<usize> {
    let end = offset.saturating_add(limit).min(rows.len());
    if offset >= end {
        return Vec::new();
    }
    // Already ordered input needs neither a permutation nor scratch space.
    if rows.windows(2).all(|w| compare(&w[0], &w[1]).is_le()) {
        return (offset..end).collect();
    }
    let mut ids: Vec<_> = (0..rows.len()).collect();
    let mut cmp = |a: &usize, b: &usize| compare(&rows[*a], &rows[*b]).then_with(|| a.cmp(b));
    if offset / 2 > rows.len() - end {
        ids.select_nth_unstable_by(offset, &mut cmp);
        if end < rows.len() {
            ids[offset..].select_nth_unstable_by(end - offset, &mut cmp);
        }
    } else {
        if end < rows.len() {
            ids.select_nth_unstable_by(end, &mut cmp);
        }
        if offset > 0 {
            ids[..end].select_nth_unstable_by(offset, &mut cmp);
        }
    }
    ids[offset..end].sort_unstable_by(cmp);
    if offset == 0 && end == rows.len() {
        ids
    } else {
        ids[offset..end].to_vec()
    }
}
