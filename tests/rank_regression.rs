use zuse::stats::*;

#[test]
fn dense_cluster_crossing_high_bit_and_sparse_tails() {
    let n = 300_001;
    let mut v: Vec<_> = (0..n)
        .map(|i| 0x7fff_ffc0 + (i * 1009 % 4096) as u32)
        .collect();
    let mut ranks: Vec<_> = (0..128).map(|i| n * (2 * i + 1) / 256).collect();
    ranks.extend([n - 1, 0, n / 2, 0]);
    for count in [0, 1, n / 4, n / 4 + 1, n / 4 + 2] {
        for (i, x) in v[..count].iter_mut().enumerate() {
            *x = if i % 2 == 0 { u32::MAX } else { 0 };
        }
        // Leave 24 of 32 samples central even with more than 25% outliers.
        if count == n / 4 + 1 {
            v.swap(n / 4, n / 4 + 1);
        }
        let mut sorted = v.clone();
        sorted.sort_unstable();
        let expected: Vec<_> = ranks.iter().map(|&k| sorted[k]).collect();
        assert_eq!(nth_many_u32(&v, &ranks), expected);
        assert_eq!(nth_many_clustered_u32(&v, &ranks), expected);
    }
}

#[test]
fn sparse_bounds_do_not_require_billions_of_counters() {
    let v = [u32::MAX - 1, 0, 7];
    assert_eq!(
        nth_many_bounded(&v, u32::MAX, &[2, 1, 1, 0]),
        [u32::MAX - 1, 7, 7, 0]
    );
    for ranks in [&[][..], &[0][..]] {
        assert!(
            std::panic::catch_unwind(|| nth_many_bounded(&[u32::MAX], u32::MAX, ranks)).is_err()
        );
    }
}

#[test]
fn bounded_dense_and_sparse_limits() {
    for bound in [1u32 << 20, (1 << 20) + 1] {
        let mut v = vec![0; bound as usize];
        v[1] = bound - 1;
        let last = v.len() - 1;
        assert_eq!(
            nth_many_bounded(&v, bound, &[last, 0, last]),
            [bound - 1, 0, bound - 1]
        );
        assert_eq!(nth_many_bounded(&[0, 0, 1], bound, &[0]), [0]);
        v[last] = bound;
        for ks in [&[][..], &[0][..]] {
            assert!(std::panic::catch_unwind(|| nth_many_bounded(&v, bound, ks)).is_err());
            assert!(std::panic::catch_unwind(|| nth_many_bounded(&[bound], bound, ks)).is_err());
        }
    }
}
