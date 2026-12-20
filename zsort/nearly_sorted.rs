//! Nearly-sorted fallback for ipnsort: an in-place, non-allocating drop-merge sort.
//!
//! `ipnsort` already scans the leading run with `find_existing_run`. If the rest of the input
//! looks nearly sorted (few descents in a small sample), we continue from the end of that run
//! with a drop-merge pass (Ernerfeldt's drop-merge sort, with its "recency" back-tracking):
//! elements that fit the growing ascending sequence are kept, the others are "dropped".
//!
//! The kept elements are compacted at the front of the slice and the dropped ones live in the
//! gap between the kept prefix and the unread suffix, so the pass needs no buffer and moves
//! elements only with `swap`: whatever `is_less` does (panic, Ord violation), the slice is
//! always a permutation of the input. Afterwards the (small) dropped block is sorted with the
//! regular ipnsort quicksort and merged back with a bounded 4 KiB stack buffer (the same stack
//! budget `smallsort` uses), using rotations to split merges that don't fit the buffer.
//!
//! Every exit path either leaves the slice sorted (returns `true`) or leaves it a permutation of
//! the input for the caller to sort conventionally (returns `false`); in both cases no element
//! is duplicated or lost.

use core::mem::{MaybeUninit, SizedTypeProperties};
use core::ptr;

use crate::sort::stable::merge::merge;
use crate::sort::unstable::quicksort::quicksort;

/// If the unsorted tail after the leading run is at most len / this, skip drop-merge and just
/// sort the tail and merge it in.
const SHORT_TAIL_DIVISOR: usize = 8;

/// Benchmark-only knobs (feature `tune`): override the constants at run time. Compiled out otherwise.
#[cfg(feature = "tune")]
pub mod tune {
    use core::sync::atomic::AtomicUsize;
    /// 0 MIN_LEN, 1 max sample descents (fixed), 2 RECENCY, 3 chunked-merge factor (0 = cost model),
    /// 4 buffer bytes (<= 65536), 5 drop-rate shift, 6 drop slack, 7 SHORT_TAIL_DIVISOR,
    /// 8 SPARSE_MERGE_RATIO (0 = never). usize::MAX = default.
    /// 9 disable run-boundary check (1), 10 DROP_MERGE_MIN_LEN.
    pub static KNOBS: [AtomicUsize; 11] = [const { AtomicUsize::new(usize::MAX) }; 11];
}
macro_rules! knob {
    ($idx:expr, $default:expr) => {{
        #[cfg(feature = "tune")]
        {
            let v = tune::KNOBS[$idx].load(core::sync::atomic::Ordering::Relaxed);
            if v == usize::MAX { $default } else { v }
        }
        #[cfg(not(feature = "tune"))]
        {
            $default
        }
    }};
}
/// Drop-rate abort: give up once dropped > (scanned >> DROP_RATE_SHIFT) + DROP_SLACK.
const DROP_RATE_SHIFT: u32 = 2;
const DROP_SLACK: usize = 16;
/// Use the galloping block-move merge when the left run is at least this many times longer.
const SPARSE_MERGE_RATIO: usize = 8;
/// Below this length the sample overhead isn't worth it (quicksort of a short slice is cheap).
pub(crate) const MIN_LEN: usize = 128;
/// Below this length only the short-tail path (no comparisons to rule out) is used: gating costs
/// ~100 cycles, ~1% of sorting 256..1024 random or few-distinct elements; see the PR notes.
pub(crate) const DROP_MERGE_MIN_LEN: usize = 2048;

/// Cheap inline pre-check for `ipnsort`: can `try_sort` possibly do anything? (No comparisons.)
#[inline(always)]
pub(crate) fn worth_trying<T>(len: usize, run_len: usize) -> bool {
    len >= MIN_LEN
        && !T::IS_ZST
        && STACK_BYTES / size_of::<T>() >= MIN_BUF_ELEMS
        && (len >= DROP_MERGE_MIN_LEN || len - run_len <= len / SHORT_TAIL_DIVISOR)
}
/// Number of evenly spaced adjacent pairs sampled after the leading run.
const SAMPLES: usize = 32;
/// Attempt drop-merge only if at most `max_sample_descents(len)` sampled pairs (out of `SAMPLES`)
/// are descents. Measured break-even: below ~640 elements quicksort is so cheap that only inputs
/// with ~1% displaced elements profit, above it inputs with 10%+ displaced elements still do.
#[inline]
fn max_sample_descents(_len: usize) -> usize {
    10
}
/// How many consecutive drops before we suspect the last kept element was the outlier.
const RECENCY: usize = 8;
/// Stack budget for the merge buffer (same as `smallsort::MAX_STACK_ARRAY_SIZE`).
const STACK_BYTES: usize = 4096;
/// Don't use the fallback for types so large that the buffer would hold fewer elements than this.
const MIN_BUF_ELEMS: usize = 16;

/// Tries to sort `v` assuming it is nearly sorted. `v[..run_len]` must be non-descending,
/// with `1 <= run_len < v.len()`.
///
/// Returns `true` if `v` is now sorted. Returns `false` if the input doesn't look nearly sorted
/// or the drop-merge pass gave up; `v` is then some permutation of the input.
#[inline(never)]
pub(crate) fn try_sort<T, F>(v: &mut [T], run_len: usize, is_less: &mut F) -> bool
where
    F: FnMut(&T, &T) -> bool,
{
    let len = v.len();
    if len < knob!(0, MIN_LEN) || T::IS_ZST || STACK_BYTES / size_of::<T>() < MIN_BUF_ELEMS {
        return false;
    }
    if run_len >= len {
        return false;
    }
    if len - run_len <= len / knob!(7, SHORT_TAIL_DIVISOR) {
        // Long sorted prefix followed by a short unsorted tail (e.g. appending to a sorted vec):
        // sort the tail and merge, no drop-merge pass needed.
        stat(&stats::SHORT_TAIL);
        sort_tail_and_merge(v, run_len, is_less);
        return true;
    }
    if len < knob!(10, DROP_MERGE_MIN_LEN) {
        return false;
    }
    if (knob!(9, 0) == 0 && starts_new_run(v, run_len, is_less)) || !looks_nearly_sorted(v, run_len, is_less) {
        stat(&stats::SAMPLE_REJECT);
        return false;
    }
    if drop_merge(v, run_len, is_less) {
        stat(&stats::DROP_MERGE_OK);
        true
    } else {
        stat(&stats::DROP_MERGE_ABORT);
        false
    }
}

/// Test/bench instrumentation (feature `stats`), compiled out otherwise.
pub mod stats {
    use core::sync::atomic::AtomicUsize;
    pub static SHORT_TAIL: AtomicUsize = AtomicUsize::new(0);
    pub static SAMPLE_REJECT: AtomicUsize = AtomicUsize::new(0);
    pub static DROP_MERGE_OK: AtomicUsize = AtomicUsize::new(0);
    pub static DROP_MERGE_ABORT: AtomicUsize = AtomicUsize::new(0);
}

#[inline(always)]
fn stat(_c: &core::sync::atomic::AtomicUsize) {
    #[cfg(feature = "stats")]
    _c.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
}

/// The leading run ended at `run_len`. If the next two elements both sort before the middle of
/// that run, the input most likely continues with another run (saw tooth, concatenated runs)
/// rather than with isolated outliers, and drop-merge would drop a whole run: skip it.
/// (In a nearly sorted input the only element of the leading run that can be a large outlier is
/// its last one, because everything after an outlier inside a non-descending run is at least as
/// large; so `v[run_len / 2]` is a regular element when `run_len >= 4`.)
#[inline]
fn starts_new_run<T, F>(v: &[T], run_len: usize, is_less: &mut F) -> bool
where
    F: FnMut(&T, &T) -> bool,
{
    let mid = run_len / 2;
    run_len >= 4
        && run_len + 2 < v.len()
        && is_less(&v[run_len + 1], &v[mid])
        && is_less(&v[run_len + 2], &v[mid])
}

/// Samples up to `SAMPLES` evenly spaced adjacent pairs in `v[run_len..]` and counts descents.
#[inline]
fn looks_nearly_sorted<T, F>(v: &[T], run_len: usize, is_less: &mut F) -> bool
where
    F: FnMut(&T, &T) -> bool,
{
    let len = v.len();
    // Pairs (i, i + 1) for i in run_len..len - 1. (The pair ending the run is a known descent.)
    let pairs = len - 1 - run_len;
    if pairs == 0 {
        return true;
    }
    let count = if pairs < SAMPLES { pairs } else { SAMPLES };
    let step = pairs / count;
    let max = knob!(1, max_sample_descents(len));
    let mut descents = 0;
    let mut i = run_len;
    let mut taken = 0;
    // Groups of 8 (branch-free inside a group); stop early once the descent rate so far is
    // clearly too high (with one descent of slack), which is the common case for random input.
    while taken < count {
        let group = if count - taken < 8 { count - taken } else { 8 };
        for _ in 0..group {
            descents += is_less(&v[i + 1], &v[i]) as usize;
            i += step;
        }
        taken += group;
        if descents * SAMPLES > max * taken + SAMPLES {
            return false;
        }
    }
    descents * SAMPLES <= max * count
}

/// In-place drop-merge pass starting after the ascending run `v[..run_len]`.
fn drop_merge<T, F>(v: &mut [T], run_len: usize, is_less: &mut F) -> bool
where
    F: FnMut(&T, &T) -> bool,
{
    let len = v.len();
    // Invariant: v[..write] is the kept, non-descending sequence (w.r.t. the comparisons made);
    // v[write..read] are the dropped elements (in no particular order); v[read..] is unread.
    // The `row` most recent drops are v[read - row..read], in input order.
    let mut write = run_len;
    let mut read = run_len;
    let mut row = 0usize;
    // Step budget: guarantees termination and bounded wasted work for any comparator.
    let mut budget = 2 * len;

    while read < len {
        if budget == 0 {
            return false;
        }
        budget -= 1;

        if write == 0 || !is_less(&v[read], &v[write - 1]) {
            // Keep v[read]. When nothing is dropped, write == read and this swap is a no-op.
            v.swap(write, read);
            write += 1;
            read += 1;
            row = 0;
            continue;
        }

        if row == 0 && write >= 2 && !is_less(&v[read], &v[write - 2]) {
            // v[read] fits before the last kept element: assume the latter is the outlier and
            // drop it instead.
            v.swap(write - 1, read);
            read += 1;
        } else if row < knob!(2, RECENCY) {
            // Drop v[read] (it already sits in the dropped gap).
            read += 1;
            row += 1;
        } else {
            // RECENCY drops in a row: the last kept element(s) were probably the outliers.
            // Un-drop the recent run, and drop the kept elements greater than its maximum.
            read -= row;
            let mut max = read;
            for j in read + 1..read + row {
                if is_less(&v[max], &v[j]) {
                    max = j;
                }
            }
            write -= 1;
            while write > 0 && is_less(&v[max], &v[write - 1]) {
                write -= 1;
                if too_many_drops(read - write, read - run_len) {
                    return false;
                }
            }
            row = 0;
        }

        if too_many_drops(read - write, read - run_len) {
            return false;
        }
    }

    // Now v[..write] is sorted, v[write..] holds the dropped elements.
    sort_tail_and_merge(v, write, is_less);
    true
}

/// `v[..mid]` is sorted; sorts `v[mid..]` with quicksort and merges the two.
fn sort_tail_and_merge<T, F>(v: &mut [T], mid: usize, is_less: &mut F)
where
    F: FnMut(&T, &T) -> bool,
{
    let tail = v.len() - mid;
    if tail == 0 {
        return;
    }
    if tail >= 2 {
        let limit = 2 * (tail | 1).ilog2();
        quicksort(&mut v[mid..], None, limit, is_less);
    }
    if mid == 0 || !is_less(&v[mid], &v[mid - 1]) {
        return;
    }
    merge_with_stack_buffer(v, mid, is_less);
}

/// Separate frame so the 4 KiB buffer is not live while the quicksort above runs (which has its
/// own small-sort stack buffers): peak explicit stack use stays at ~4 KiB like the rest of ipnsort.
#[inline(never)]
fn merge_with_stack_buffer<T, F>(v: &mut [T], mid: usize, is_less: &mut F)
where
    F: FnMut(&T, &T) -> bool,
{
    #[cfg(not(feature = "tune"))]
    let mut storage = AlignedStorage::<T, STACK_BYTES>::new();
    #[cfg(feature = "tune")]
    let mut storage = AlignedStorage::<T, 65536>::new();
    let buf = storage.as_uninit_slice_mut();
    let cap = (knob!(4, STACK_BYTES) / size_of::<T>()).min(buf.len()).max(1);
    merge_bounded(v, mid, &mut buf[..cap], is_less);
}

/// Give up once more than ~1/4 of the scanned elements (plus some slack) have been dropped.
#[inline(always)]
fn too_many_drops(dropped: usize, scanned: usize) -> bool {
    dropped > (scanned >> knob!(5, DROP_RATE_SHIFT as usize)) + knob!(6, DROP_SLACK)
}

/// Merges the non-descending runs `v[..mid]` and `v[mid..]` (the right one is expected to be the
/// shorter) using only `buf` as scratch, splitting with rotations when neither run fits in `buf`.
/// Panic safe: `merge` is the stable-sort merge with its drop guard; rotations don't compare.
fn merge_bounded<T, F>(mut v: &mut [T], mut mid: usize, buf: &mut [MaybeUninit<T>], is_less: &mut F)
where
    F: FnMut(&T, &T) -> bool,
{
    let cap = buf.len();
    debug_assert!(cap > 0);
    loop {
        if mid == 0 || mid >= v.len() {
            return;
        }
        // Trim what is already in place: the left elements <= the first right element, and the
        // right elements >= the last left element (binary searches, like timsort's gallop).
        let skip = upper_bound(&v[..mid], &v[mid], is_less);
        v = &mut v[skip..];
        mid -= skip;
        if mid == 0 {
            return;
        }
        let keep = lower_bound_lt(&v[mid..], &v[mid - 1], is_less);
        v = &mut v[..mid + keep];
        let len = v.len();
        if keep == 0 {
            return;
        }
        if is_less(&v[len - 1], &v[0]) {
            // Every right element precedes every left element.
            v.rotate_left(mid);
            return;
        }
        let right = len - mid;
        if mid.min(right) <= cap {
            let ratio = knob!(8, SPARSE_MERGE_RATIO);
            if right <= cap && ratio != 0 && right.saturating_mul(ratio) <= mid {
                merge_sparse_right(v, mid, buf, is_less);
            } else {
                merge(v, buf, mid, is_less);
            }
            return;
        }

        // Split off the top `take` elements C = v[c..] of the right run. Every element of the
        // left run that must go after C[0] (K2 = v[p..mid]) is greater than all of D' = v[mid..c],
        // so rotating [K2][D'] -> [D'][K2] leaves two independent merges: [K1][D'] and [K2][C].
        // Chunked (take = cap) moves ~right^2 / (2 cap) dropped elements through rotations in total;
        // halving moves ~len / 2 elements per level for log2(right / cap) levels. Pick the cheaper.
        let chunked = {
            let f = knob!(3, 0);
            if f != 0 {
                right <= f * cap
            } else {
                let levels = (right / cap).ilog2() as usize + 1;
                (right / 2).saturating_mul(right / cap) <= (len / 2).saturating_mul(levels)
            }
        };
        let take = if chunked { cap } else { right / 2 };
        let c = len - take;
        let p = upper_bound(&v[..mid], &v[c], is_less);
        v[p..c].rotate_left(mid - p);
        let split = p + (c - mid);

        let (lo, hi) = v.split_at_mut(split);
        merge_bounded(hi, mid - p, buf, is_less);
        v = lo;
        mid = p;
    }
}

/// Merges the non-descending runs `v[..mid]` and `v[mid..]` where the right run is short
/// (`len - mid <= buf.len()`) and much shorter than the left one, as is typical for the dropped
/// elements: the right run is moved to `buf`, then from the back each of its elements finds its
/// place by galloping through the left run, and the left elements above it are moved up as one
/// block (`ptr::copy`). Costs O(right * log(mid / right)) comparisons instead of O(len).
fn merge_sparse_right<T, F>(v: &mut [T], mid: usize, buf: &mut [MaybeUninit<T>], is_less: &mut F)
where
    F: FnMut(&T, &T) -> bool,
{
    let len = v.len();
    if mid == 0 || mid >= len || len - mid > buf.len() {
        return;
    }
    let right = len - mid;

    // SAFETY: `right <= buf.len()` and `mid < len` were checked. Invariant at every point where
    // `is_less` may be called: `v[..i]` holds the unmerged left elements, `v[i..i + j]` is a gap,
    // `buf[..j]` holds the unmerged right elements and `v[i + j..]` is final. `gap` copies
    // `buf[..j]` into `v[i..i + j]` when dropped (also on panic), so `v` is always restored to a
    // permutation of its input, with every observation made by `is_less` preserved (comparisons
    // only ever see the single live copy of each element).
    unsafe {
        let base = v.as_mut_ptr();
        let b = buf.as_mut_ptr().cast::<T>();
        ptr::copy_nonoverlapping(base.add(mid), b, right);
        let mut gap = Gap { src: b, len: right, dst: base.add(mid) };

        let mut i = mid;
        let mut j = right;
        while j > 0 {
            let x = &*b.add(j - 1);
            let p = gallop_upper_from_right(base, i, x, is_less);
            // v[p..i] are all greater than x: move them up past the gap, then put x below them.
            ptr::copy(base.add(p), base.add(p + j), i - p);
            ptr::copy_nonoverlapping(b.add(j - 1), base.add(p + j - 1), 1);
            i = p;
            j -= 1;
            gap.dst = base.add(i);
            gap.len = j;
        }
    }
}

/// When dropped, moves `len` elements from `src` to `dst`.
struct Gap<T> {
    src: *const T,
    len: usize,
    dst: *mut T,
}

impl<T> Drop for Gap<T> {
    fn drop(&mut self) {
        // SAFETY: see `merge_sparse_right`.
        unsafe { ptr::copy_nonoverlapping(self.src, self.dst, self.len) };
    }
}

/// For the non-descending `base[..i]`, returns the index of the first element greater than `x`,
/// searching exponentially from the right end. Always returns a value in `0..=i` and only reads
/// `base[..i]`, whatever `is_less` does.
///
/// # Safety
/// `base[..i]` must be valid for reads.
#[inline]
unsafe fn gallop_upper_from_right<T, F>(base: *const T, i: usize, x: &T, is_less: &mut F) -> usize
where
    F: FnMut(&T, &T) -> bool,
{
    // Invariant: base[hi..i] are greater than x.
    let mut hi = i;
    let mut step = 1;
    let mut lo = 0;
    while step <= hi {
        let k = hi - step;
        // SAFETY: k < hi <= i.
        if is_less(x, unsafe { &*base.add(k) }) {
            hi = k;
            step *= 2;
        } else {
            lo = k + 1;
            break;
        }
    }
    // Binary search for the first element greater than x in base[lo..hi].
    let mut size = hi - lo;
    while size > 0 {
        let half = size / 2;
        // SAFETY: lo + half < lo + size <= hi <= i.
        if is_less(x, unsafe { &*base.add(lo + half) }) {
            size = half;
        } else {
            lo += half + 1;
            size -= half + 1;
        }
    }
    lo
}

/// Index of the first element of the non-descending `v` that is greater than `x`.
/// Always returns a value in `0..=v.len()`, whatever `is_less` does.
#[inline]
fn upper_bound<T, F>(v: &[T], x: &T, is_less: &mut F) -> usize
where
    F: FnMut(&T, &T) -> bool,
{
    let mut lo = 0;
    let mut size = v.len();
    while size > 0 {
        let half = size / 2;
        // lo + half < lo + size <= v.len()
        if is_less(x, &v[lo + half]) {
            size = half;
        } else {
            lo += half + 1;
            size -= half + 1;
        }
    }
    lo
}

/// Number of leading elements of the non-descending `v` that are less than `x`.
/// Always returns a value in `0..=v.len()`, whatever `is_less` does.
#[inline]
fn lower_bound_lt<T, F>(v: &[T], x: &T, is_less: &mut F) -> usize
where
    F: FnMut(&T, &T) -> bool,
{
    let mut lo = 0;
    let mut size = v.len();
    while size > 0 {
        let half = size / 2;
        if is_less(&v[lo + half], x) {
            lo += half + 1;
            size -= half + 1;
        } else {
            size = half;
        }
    }
    lo
}

/// Stack scratch space of `N` bytes, aligned for `T` (same as in `core::slice::sort::stable`).
#[repr(C)]
struct AlignedStorage<T, const N: usize> {
    _align: [T; 0],
    storage: [MaybeUninit<u8>; N],
}

impl<T, const N: usize> AlignedStorage<T, N> {
    fn new() -> Self {
        Self { _align: [], storage: [const { MaybeUninit::uninit() }; N] }
    }

    fn as_uninit_slice_mut(&mut self) -> &mut [MaybeUninit<T>] {
        let len = N / size_of::<T>();
        // SAFETY: `_align` ensures we are correctly aligned, and `len` elements fit in N bytes.
        unsafe { core::slice::from_raw_parts_mut(self.storage.as_mut_ptr().cast(), len) }
    }
}
