use itertools::Itertools;
use std::{hint::black_box, time::Instant};
fn run(method: usize, a: &[u64], offset: usize, limit: usize) -> Vec<usize> {
    let k = offset.saturating_add(limit).min(a.len());
    if method == 0 {
        return zuse::sort::page_by(a, offset, limit, Ord::cmp);
    }
    if k <= offset {
        return vec![];
    }
    let pairs = a.iter().copied().enumerate().map(|(i, x)| (x, i));
    if method == 5 && offset > a.len() - k {
        return pairs
            .map(std::cmp::Reverse)
            .k_smallest_relaxed(a.len() - offset)
            .rev()
            .take(k - offset)
            .map(|std::cmp::Reverse((_, i))| i)
            .collect();
    }
    if method == 1 || method == 5 {
        return pairs
            .k_smallest_relaxed(k)
            .skip(offset)
            .map(|(_, i)| i)
            .collect();
    }
    let mut v: Vec<_> = pairs.collect();
    if method == 7 && offset > a.len() - k {
        v.select_nth_unstable(offset);
        if k < v.len() {
            v[offset..].select_nth_unstable(k - offset);
        }
        v[offset..k].sort_unstable();
        return v[offset..k].iter().map(|p| p.1).collect();
    }
    if k < v.len() {
        v.select_nth_unstable(k);
    }
    if method == 2 {
        v[..k].sort_unstable();
    } else {
        if offset > 0 {
            v[..k].select_nth_unstable(offset);
        }
        v[offset..k].sort_unstable();
    }
    v[offset..k].iter().map(|p| p.1).collect()
}
fn oracle(a: &[u64], offset: usize, limit: usize) -> Vec<usize> {
    let mut ids: Vec<_> = (0..a.len()).collect();
    ids.sort_by_key(|&i| a[i]);
    ids.into_iter().skip(offset).take(limit).collect()
}
fn main() {
    let seed: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let nearest = std::env::args().nth(2).as_deref() == Some("--nearest");
    let mut r = seed;
    for a in [&[][..], &[1][..], &[9, 0, 3, 3, 1, 1], &[0; 65]] {
        for off in 0..=a.len() + 1 {
            for lim in [0, 1, 3, 19, usize::MAX] {
                for m in [0, 1, 2, 3, 5, 7] {
                    assert_eq!(run(m, a, off, lim), oracle(a, off, lim));
                }
            }
        }
    }
    println!("seed,keys,offset,limit,round,order,zsort_ns,itertools_ns,prefix_ns,window_ns");
    let orders = [[0, 1, 3, 2], [1, 2, 0, 3], [2, 3, 1, 0], [3, 0, 2, 1]];
    for (kind, mask) in [("wide", u64::MAX), ("ties", 15)] {
        for offset in [0, 500, 45000] {
            let limit = 50;
            for rep in 0..28 {
                let a: Vec<_> = (0..50000)
                    .map(|_| {
                        r ^= r << 13;
                        r ^= r >> 7;
                        r ^= r << 17;
                        r & mask
                    })
                    .collect();
                let expected = oracle(&a, offset, limit);
                let mut times = [0; 4];
                let order = rep % 4;
                for m in orders[order] {
                    let method = if nearest && (m == 1 || m == 3) {
                        m + 4
                    } else {
                        m
                    };
                    let t = Instant::now();
                    let result = black_box(run(
                        method,
                        black_box(&a),
                        black_box(offset),
                        black_box(limit),
                    ));
                    times[m] = t.elapsed().as_nanos();
                    assert_eq!(result, expected);
                }
                if rep >= 4 {
                    println!(
                        "{seed},{kind},{offset},{limit},{rep},{order},{},{},{},{}",
                        times[0], times[1], times[2], times[3]
                    );
                }
            }
        }
    }
}
