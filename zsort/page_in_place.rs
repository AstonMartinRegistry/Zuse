/// Destructive selection when ties are interchangeable or the key is total.
/// Only the returned range is sorted. Elements outside may be permuted.
pub fn page_in_place<T>(
    values: &mut [T],
    offset: usize,
    limit: usize,
    mut cmp: impl FnMut(&T, &T) -> std::cmp::Ordering,
) -> &mut [T] {
    let n = values.len();
    let end = offset.saturating_add(limit).min(n);
    if end <= offset {
        return &mut values[..0];
    }
    if !values.is_sorted_by(|a, b| !cmp(a, b).is_gt()) {
        if offset / 2 > n - end {
            values.select_nth_unstable_by(offset, &mut cmp);
            if end < n {
                values[offset..].select_nth_unstable_by(end - offset, &mut cmp);
            }
        } else {
            if end < n {
                values.select_nth_unstable_by(end, &mut cmp);
            }
            if offset > 0 {
                values[..end].select_nth_unstable_by(offset, &mut cmp);
            }
        }
        values[offset..end].sort_unstable_by(cmp);
    }
    &mut values[offset..end]
}
