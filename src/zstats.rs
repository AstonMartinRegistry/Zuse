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
    let ranks: Vec<_> = ps
        .iter()
        .map(|&p| {
            let p = usize::from(p);
            // Split before multiplication so even the largest valid slice fits.
            ((n / 100) * p + ((n % 100) * p).div_ceil(100)).saturating_sub(1)
        })
        .collect();
    Some(nth_many_u32(values, &ranks))
}
