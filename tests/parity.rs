use zuse::{find, itoa, sort, stats};

fn data(n: usize) -> Vec<u32> {
    let mut x = 151u32;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x
        })
        .collect()
}
#[test]
fn ranks() {
    for n in [0, 1, 511, 4096, 4097, 9001, 16383, 16384, 16387, 65536] {
        for mask in [0, 1, 255, 2047, 2048, 4095, 16383, 65535, 0xffffffff] {
            let a: Vec<_> = data(n)
                .iter()
                .map(|x| (x & mask) | (!mask & 0xabcd0000))
                .collect();
            let mut b = a.clone();
            b.sort_unstable();
            let mut ks: Vec<_> = (0..n).step_by(13).rev().collect();
            if n > 0 {
                ks.extend([0, n - 1, n / 2, n / 2]);
            }
            assert_eq!(
                stats::nth_many_u32(&a, &ks),
                ks.iter().map(|&k| b[k]).collect::<Vec<_>>()
            );
            assert!(stats::nth_many_u32(&a, &[]).is_empty());
        }
    }
    assert_eq!(
        stats::nth_many_bounded(&[2, 1, 1, 0], 3, &[3, 0, 2, 2]),
        [2, 0, 1, 1]
    );
}
#[test]
#[should_panic]
fn invalid_rank() {
    stats::nth_u32(&[], 0);
}
#[test]
fn stable() {
    for n in [0, 1, 511, 512, 513, 2048, 32769] {
        for mask in [0, 0xff, 0xff00ff, 0xff00000000000000, u64::MAX] {
            let mut a: Vec<_> = data(n)
                .into_iter()
                .enumerate()
                .map(|(i, x)| {
                    (
                        ((x as u64).wrapping_mul(0x9e3779b97f4a7c15)) & mask,
                        i.to_string(),
                    )
                })
                .collect();
            let mut b = a.clone();
            b.sort_by_key(|x| x.0);
            sort::by_u64(&mut a, |x| x.0);
            assert_eq!(a, b);
        }
    }
}
#[test]
fn cached_and_panic() {
    let mut a = data(4096);
    let before = a.clone();
    let mut calls = 0;
    sort::by_u64(&mut a, |_| {
        calls += 1;
        calls
    });
    assert_eq!(calls, 4096);
    assert_eq!(a, before);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sort::by_u64(&mut a, |_| {
            calls += 1;
            assert_ne!(calls, 4300);
            0
        })
    }));
    assert!(result.is_err());
    assert_eq!(a, before);
}
#[test]
fn search() {
    for q in ["", "a", "abc", "😃", "中文", "\0", "aabc"] {
        let f = find::Finder::new(q);
        let s = find::ShortFinder::new(q);
        for t in ["", "aaaabc", "中文😃", "\0", "ab", "aa😃"] {
            assert_eq!(f.find(t), t.find(q));
            assert_eq!(s.contains(t), t.contains(q));
            assert_eq!(f.contains(t), t.contains(q));
        }
    }
}
#[test]
fn format() {
    for x in [i128::MIN, -1, 0, 1, i128::MAX] {
        assert_eq!(itoa::to_string(x), x.to_string());
    }
    for x in data(5000)
        .into_iter()
        .map(|x| u128::MAX / ((x as u128) + 1))
        .chain([u128::MAX, 0, 1, 10, 100])
    {
        assert_eq!(itoa::to_string(x), x.to_string());
    }
}
#[test]
#[should_panic]
fn reject_invalid_text() {
    #[derive(Copy, Clone)]
    struct Invalid;
    impl itoa::Integer for Invalid {
        fn write(self, b: &mut [u8; 40]) -> usize {
            b[39] = 255;
            39
        }
    }
    let _ = itoa::to_string(Invalid);
}
#[test]
fn copy_sort() {
    for n in [0, 511, 512, 32768] {
        for mask in [0, 255, 2047, 0xff000000000000ff, u64::MAX] {
            let mut a: Vec<_> = data(n)
                .into_iter()
                .enumerate()
                .map(|(i, x)| ((x as u64).wrapping_mul(0x9e3779b97f4a7c15) & mask, i))
                .collect();
            let mut b = a.clone();
            b.sort_by_key(|x| x.0);
            sort::copy_by_u64(&mut a, |x| x.0);
            assert_eq!(a, b);
        }
    }
}

#[test]
fn stable_window_with_ties() {
    for n in [0, 1, 2, 7, 16, 129, 8193] {
        let rows: Vec<_> = data(n).into_iter().map(|x| x % 11).collect();
        for desc in [false, true] {
            let cmp = |a: &u32, b: &u32| if desc { b.cmp(a) } else { a.cmp(b) };
            let mut expected: Vec<_> = (0..n).collect();
            expected.sort_by(|&a, &b| cmp(&rows[a], &rows[b]));
            for start in [0, 1, n / 3, n / 2, n.saturating_sub(1), n, usize::MAX] {
                for count in [0, 1, 2, 7, 33, n, usize::MAX] {
                    let result = sort::page_by(&rows, start, count, cmp);
                    assert_eq!(
                        result,
                        expected[start.min(n)..start.saturating_add(count).min(n)]
                    );
                }
            }
        }
    }
}

#[test]
fn rank_boundary_and_late_outliers() {
    for n in [16383, 16384, 16385, 16386, 16387, 32768] {
        let mut a: Vec<_> = data(n)
            .into_iter()
            .map(|x| 0x7fff_fc00 + (x % 2048))
            .collect();
        for last in [0x8000_0001, 0, u32::MAX] {
            a[n - 1] = last;
            let mut sorted = a.clone();
            sorted.sort_unstable();
            let ks = [n - 1, 0, n / 2, n / 5, 0];
            assert_eq!(
                stats::nth_many_clustered_u32(&a, &ks),
                ks.map(|i| sorted[i])
            );
        }
    }
}

#[test]
fn clustered_extremes() {
    for lo in [0, 65535, u32::MAX - 2047] {
        let v: Vec<_> = data(32003).into_iter().map(|x| lo + (x & 2047)).collect();
        let mut sorted = v.clone();
        sorted.sort_unstable();
        let ranks = [0, 1, 5000, 17777, 32002];
        assert_eq!(
            stats::nth_many_clustered_u32(&v, &ranks),
            ranks.map(|i| sorted[i])
        );
    }
}
