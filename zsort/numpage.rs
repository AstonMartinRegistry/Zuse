#![forbid(unsafe_code)]
use crate::sort;
/// Original positions of the requested ascending u32 page, with stable ties.
/// Experimental. Extreme outliers can make packed selection faster.
pub fn page(v: &[u32], off: usize, limit: usize) -> Vec<usize> {
    window::<true>(v, off, limit)
}
fn window<const SKIP: bool>(v: &[u32], off: usize, limit: usize) -> Vec<usize> {
    let end = off.saturating_add(limit).min(v.len());
    if off >= end {
        return vec![];
    }
    if v.len() < 2048 || v.len() > u32::MAX as usize {
        return sort::page_by(v, off, limit, Ord::cmp);
    }
    if v.is_sorted() {
        return (off..end).collect();
    }
    // Reverse runs while preserving original positions within each tie.
    if v.is_sorted_by(|a, b| a >= b) {
        let mut ans = Vec::with_capacity(end - off);
        let mut p = off;
        while p < end {
            let key = v[v.len() - 1 - p];
            let left = v.partition_point(|&x| x > key);
            let right = v.partition_point(|&x| x >= key);
            let begin = left + (p - (v.len() - right));
            let len = (right - begin).min(end - p);
            ans.extend(begin..begin + len);
            p += len;
        }
        return ans;
    }
    if end.min(v.len() - off) <= 96 {
        return edge(v, off, end);
    }
    let (min, max) = v
        .iter()
        .fold((u32::MAX, 0u32), |(a, b), &x| (a.min(x), b.max(x)));
    let shift = (32 - (max - min).leading_zeros()).saturating_sub(10);
    let bin = |x: u32| ((x - min) >> shift) as usize;
    let mut h = vec![0usize; 1024];
    for &x in v {
        h[bin(x)] += 1;
    }
    for i in 1..h.len() {
        h[i] += h[i - 1]
    }
    let a = h.partition_point(|&x| x <= off);
    let b = h.partition_point(|&x| x < end);
    let base = if a == 0 { 0 } else { h[a - 1] };

    // Avoid sorting an entire congested bucket when only a small page is needed.
    if shift != 0 && h[b] - base > v.len() / 3 {
        let mut rows: Vec<_> = v
            .iter()
            .enumerate()
            .map(|(i, &x)| ((x as u64) << 32) | i as u64)
            .collect();
        return refine(&mut rows, off, end);
    }
    let mut rows = Vec::with_capacity(h[b] - base);
    let lower = min + ((a as u32) << shift);
    let delta = ((b as u32 - a as u32 + 1) << shift).wrapping_sub(1);
    let mut collect = |i: usize, x: u32| {
        if x.wrapping_sub(lower) <= delta {
            rows.push(((x as u64) << 32) | i as u64)
        }
    };
    if SKIP {
        let (blocks, last) = v.as_chunks::<16>();
        for (i, c) in blocks.iter().enumerate() {
            if c.iter()
                .fold(0u32, |a, &x| a | u32::from(x.wrapping_sub(lower) <= delta))
                == 0
            {
                continue;
            }
            for (j, &x) in c.iter().enumerate() {
                collect(i * 16 + j, x)
            }
        }
        for (i, &x) in last.iter().enumerate() {
            collect(blocks.len() * 16 + i, x)
        }
    } else {
        for (i, &x) in v.iter().enumerate() {
            collect(i, x)
        }
    }
    if a == b && shift == 0 {
        return rows[off - base..end - base]
            .iter()
            .map(|&x| x as u32 as usize)
            .collect();
    }
    refine(&mut rows, off - base, end - base)
}
fn refine(rows: &mut [u64], o: usize, e: usize) -> Vec<usize> {
    if rows.len() > (e - o).saturating_mul(2) {
        if o > rows.len() - e {
            if o > 0 {
                rows.select_nth_unstable(o);
            }
            if e < rows.len() {
                rows[o..].select_nth_unstable(e - o);
            }
        } else {
            if e < rows.len() {
                rows.select_nth_unstable(e);
            }
            if o > 0 {
                rows[..e].select_nth_unstable(o);
            }
        }
    }
    if rows.len() > (e - o).saturating_mul(2) {
        rows[o..e].sort_unstable();
    } else {
        rows.sort_unstable();
    }
    rows[o..e].iter().map(|&x| x as u32 as usize).collect()
}
fn edge(v: &[u32], off: usize, end: usize) -> Vec<usize> {
    use std::collections::BinaryHeap;
    let tail = end > v.len() - off;
    let mask = if tail { u64::MAX } else { 0 };
    let keep = end.min(v.len() - off);
    let mut iter = v
        .iter()
        .enumerate()
        .map(|(i, &x)| (((x as u64) << 32) | i as u64) ^ mask);
    let mut q = BinaryHeap::from(iter.by_ref().take(keep).collect::<Vec<_>>());
    for x in iter {
        if x < *q.peek().unwrap() {
            *q.peek_mut().unwrap() = x;
        }
    }
    let mut rows = q.into_sorted_vec();
    if tail {
        rows.reverse()
    }
    let start = if tail { 0 } else { off };
    rows[start..start + end - off]
        .iter()
        .map(|&x| (x ^ mask) as u32 as usize)
        .collect()
}
