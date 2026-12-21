//! Ready-made, locally calibrated routes. Pass the current implementation as
//! the control. Keep each route for many batches. Sampling guides performance
//! only. All candidates must handle every legal input of their operation.
use crate::{phase3, route::Route};

/// One input is an ordered batch of independent rows.
pub type Rows = [Vec<u8>];
pub type Batch<I, B, C> = Route<I, usize, fn(&I) -> Option<usize>, B, C>;
/// A decimal writer calibrated for batches of unsigned integers.
pub type DecimalBatch<B> = Batch<[u32], B, fn(&[u32]) -> String>;
/// A byte sorter calibrated for batches of rows.
pub type SortedBatch<B> = Batch<Rows, B, fn(&Rows) -> Vec<u8>>;
pub type Flags<B> = Batch<Rows, B, fn(&Rows) -> Vec<bool>>;

fn sampled<T>(items: &[T]) -> impl Iterator<Item = &T> {
    // Bounded inspection, including both endpoints.
    let n = items.len().min(16);
    (0..n).map(move |i| &items[i * (items.len() - 1) / (n - 1).max(1)])
}

fn small_ids(xs: &[u32]) -> Option<usize> {
    if xs.len() < 8 || sampled(xs).any(|&x| x >= 1000) {
        return None;
    }
    Some(xs.len().ilog2() as usize)
}

/// Format unsigned decimal numbers, one LF after every value.
pub fn decimal<B: Fn(&[u32]) -> String>(base: B, inputs: &[&[u32]]) -> DecimalBatch<B> {
    Route::calibrate(
        small_ids,
        base,
        |xs| {
            let mut out = String::with_capacity(xs.len().saturating_mul(4));
            phase3::append_u32_lines(&mut out, xs);
            out
        },
        inputs,
    )
}

fn ascii(rows: &Rows) -> Option<usize> {
    if rows.len() < 16 || sampled(rows).any(|r| !(8..=32).contains(&r.len()) || !r.is_ascii()) {
        return None;
    }
    Some(rows.len().ilog2() as usize)
}

/// Return one validity flag per complete field. Never supplies error offsets.
pub fn utf8<B: Fn(&Rows) -> Vec<bool>>(base: B, inputs: &[&Rows]) -> Flags<B> {
    Route::calibrate(
        ascii,
        base,
        |rows| rows.iter().map(|r| phase3::verify_field(r)).collect(),
        inputs,
    )
}

fn clustered(rows: &Rows) -> Option<usize> {
    let width = rows.first()?.len();
    if rows.len() < 16
        || !(24..=256).contains(&width)
        || sampled(rows).any(|r| r.len() != width || r[..4] != [r[0]; 4])
    {
        return None;
    }
    Some(width * 128 + rows.len().ilog2() as usize)
}

/// Sort each row independently and concatenate its bytes in row order.
pub fn sort<B: Fn(&Rows) -> Vec<u8>>(base: B, inputs: &[&Rows]) -> SortedBatch<B> {
    Route::calibrate(
        clustered,
        base,
        |rows| {
            let mut out = Vec::with_capacity(rows.iter().map(Vec::len).sum());
            for row in rows {
                phase3::append_sorted_bytes(row, &mut out);
            }
            out
        },
        inputs,
    )
}

fn records(rows: &Rows) -> Option<usize> {
    if rows.len() < 16 {
        return None;
    }
    let longest = sampled(rows).map(Vec::len).max()?;
    if longest == 0 {
        return None;
    }
    Some(longest.ilog2() as usize * 128 + rows.len().ilog2() as usize)
}

/// Return one any-match flag per row. The control must use the same immutable
/// dictionary. Compile the dictionary once, outside the measured operation.
/// Unsupported dictionaries and sets smaller than twelve use the control.
pub fn search<'a, B: Fn(&Rows) -> Vec<bool>>(
    patterns: &[&'a [u8]],
    base: B,
    inputs: &[&Rows],
) -> Batch<Rows, B, impl Fn(&Rows) -> Vec<bool> + 'a> {
    let set = phase3::AdaptiveSet::new(patterns);
    let supported = patterns.len() >= 12 && set.is_some();
    let classify: fn(&Rows) -> Option<usize> = if supported { records } else { |_| None };
    Route::calibrate(
        classify,
        base,
        move |rows| {
            let matcher = set
                .as_ref()
                .expect("unsupported sets always use the control");
            rows.iter().map(|row| matcher.is_match(row)).collect()
        },
        inputs,
    )
}
