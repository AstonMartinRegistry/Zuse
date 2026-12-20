//! `zalloc`: a general-purpose global allocator written from scratch for Rust programs, tuned for
//! web-server-shaped allocation (many small `String`/`Vec`/`serde` buffers, tasks moving between worker
//! threads).
//!
//! ```ignore
//! #[global_allocator]
//! static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;
//! ```
//!
//! See `NOTES.md` for the design and the safety argument.

pub mod check;
mod checks;
mod heap;
mod large;
mod lock;
mod os;
pub mod prng;
mod segment;
pub mod sizes;
pub mod workloads;

use core::alloc::{GlobalAlloc, Layout};
use core::ptr;
use segment::{Block, block_of, page_of, segment_of};
use sizes::{MAX_CLASS_SIZE, block_size, class_of};

/// The allocator. A zero-sized handle: all state is global or per thread, so any number of `ZAlloc` values
/// (including non-`'static` ones) share it, and moving or dropping one is harmless.
#[derive(Clone, Copy, Debug, Default)]
pub struct ZAlloc;

/// Allocator-wide counters (relaxed, approximate under concurrency).
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub segments_mapped: usize,
    pub segments_unmapped: usize,
    pub segments_reused: usize,
    pub segments_abandoned_now: usize,
    pub segments_spare_now: usize,
    pub spare_limit: usize,
}

pub fn stats() -> Stats {
    use core::sync::atomic::Ordering::Relaxed;
    Stats {
        segments_mapped: segment::SEG_MAPPED.load(Relaxed),
        segments_unmapped: segment::SEG_UNMAPPED.load(Relaxed),
        segments_reused: segment::SEG_REUSED.load(Relaxed),
        segments_abandoned_now: segment::ABANDONED_COUNT.load(Relaxed),
        segments_spare_now: segment::spare_counts().0,
        spare_limit: segment::spare_counts().1,
    }
}

/// Whether the calling thread currently has its own heap (it gets one on its first allocation).
#[doc(hidden)]
pub use heap::census;

pub fn thread_has_heap() -> bool {
    heap::has_heap()
}

/// The class for a layout, or `None` for a block mapped on its own. A pure function of the layout, so
/// `alloc`, `dealloc` and `realloc` always agree.
#[inline(always)]
fn route(size: usize, align: usize) -> Option<usize> {
    if align <= 16 {
        let s = (size + align - 1) & !(align - 1);
        if s <= MAX_CLASS_SIZE { Some(class_of(s)) } else { None }
    } else {
        route_aligned(size, align)
    }
}

/// Alignment over 16: a class whose block size is a multiple of `align` serves it directly (page starts
/// are 4 KiB-aligned), otherwise a block with `align - 8` bytes of slack is aligned inside.
#[inline(never)]
fn route_aligned(size: usize, align: usize) -> Option<usize> {
    if align > os::OS_PAGE {
        return None;
    }
    // `Layout` guarantees that rounding `size` up to `align` does not overflow `isize`.
    let s = (size + align - 1) & !(align - 1);
    if s <= MAX_CLASS_SIZE {
        let c = class_of(s);
        if block_size(c) % align == 0 {
            return Some(c);
        }
    }
    let s = size + align - 8;
    if s <= MAX_CLASS_SIZE { Some(class_of(s)) } else { None }
}

#[inline(always)]
unsafe fn class_alloc(c: usize, size: usize, align: usize, zero: bool) -> *mut u8 {
    let h = heap::tls_heap();
    // The block holds `size` bytes after aligning: either it is a multiple of `align` (so each block start is
    // aligned) or it has `align - 8` bytes of slack.
    debug_assert!(
        c < sizes::NCLASS
            && size <= block_size(c)
            && (align <= 16 || block_size(c) % align == 0 || size + align - 8 <= block_size(c))
    );
    // SAFETY: `h` is this thread's heap pointer (or a sentinel), as `alloc_class` requires.
    // For over-aligned blocks `p` sits at most `align - 8` past the block start, so zeroing `size + align`
    // bytes from the start (capped at the block) covers `p..p+size`.
    let zlen = if align > 16 { (size + align).min(block_size(c)) } else { size };
    let block = unsafe { if zero { heap::alloc_class_zeroed(h, c, zlen) } else { heap::alloc_class(h, c) } };
    if block.is_null() {
        return block;
    }
    let p = if align > 16 { block.map_addr(|a| (a + align - 1) & !(align - 1)) } else { block };
    debug_assert!(p.addr() % align == 0 && p.addr() + size <= block.addr() + block_size(c));
    // SAFETY: the block is ours and `p..p+size` lies inside it.
    unsafe { checks::on_alloc(block, block_size(c), p, size, true) };
    p
}

#[cold]
unsafe fn alloc_cold(size: usize, align: usize, zero: bool) -> *mut u8 {
    debug_assert!(align.is_power_of_two());
    match route(size, align) {
        // SAFETY: forwarding a routed layout (`class_alloc` asserts the block fits).
        Some(c) => unsafe { class_alloc(c, size, align, zero) },
        None => large::alloc(size, align, zero, false),
    }
}

/// # Safety
/// `p` was returned for a layout that routes to a class, with alignment `align`, and is no longer used.
#[inline(always)]
unsafe fn class_free(p: *mut u8, size: usize, align: usize) {
    debug_assert!(route(size, align).is_some());
    // SAFETY: by contract `p` is in a live block of a small/medium page.
    unsafe {
        let seg = segment_of(p);
        debug_assert!(segment::check_segment(seg));
        let page = page_of(seg, p);
        let block: *mut Block = if align <= 16 { p.cast() } else { block_of(page, p) };
        checks::on_free(seg, page, block.cast(), p, size, align);
        heap::free_block(block);
    }
}

// SAFETY: every block handed out is exclusively the caller's until freed (pages hand each block to one
// owner: `free` lists are owner-only, `thread_free` is a lock-free push-only stack that the owner takes whole,
// recent bins are per thread); blocks are aligned and at least `size` bytes (`route` and `class_alloc`
// debug-assert it); `dealloc`/`realloc` recompute the same route from the same layout, so a block always
// returns to the path it came from. See NOTES.md for the full argument.
unsafe impl GlobalAlloc for ZAlloc {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let (size, align) = (layout.size(), layout.align());
        if align <= 16 && size <= MAX_CLASS_SIZE {
            let c = class_of((size + align - 1) & !(align - 1));
            debug_assert_eq!(route(size, align), Some(c));
            // SAFETY: a class layout.
            return unsafe { class_alloc(c, size, align, false) };
        }
        debug_assert!(layout.size() <= isize::MAX as usize - (align - 1));
        // SAFETY: forwarding.
        unsafe { alloc_cold(size, align, false) }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let (size, align) = (layout.size(), layout.align());
        if align <= 16 && size <= MAX_CLASS_SIZE {
            let c = class_of((size + align - 1) & !(align - 1));
            debug_assert_eq!(route(size, align), Some(c));
            // SAFETY: a class layout.
            return unsafe { class_alloc(c, size, align, true) };
        }
        debug_assert!(layout.size() <= isize::MAX as usize - (align - 1));
        // SAFETY: forwarding.
        unsafe { alloc_cold(size, align, true) }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let (size, align) = (layout.size(), layout.align());
        debug_assert!(!ptr.is_null() && ptr.addr() % align == 0);
        if align <= 16 && size <= MAX_CLASS_SIZE {
            // SAFETY: the `GlobalAlloc` contract: `ptr` came from us with this layout, which routes to a class.
            return unsafe { class_free(ptr, size, align) };
        }
        // SAFETY: as above; the route is the same as at allocation.
        unsafe { dealloc_cold(ptr, size, align) }
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let (old_size, align) = (layout.size(), layout.align());
        match (route(old_size, align), route(new_size, align)) {
            (Some(_), Some(_)) => {
                // SAFETY: `ptr` is in a live class block; its page's block size is fixed while it is out.
                unsafe {
                    let seg = segment_of(ptr);
                    debug_assert!(segment::check_segment(seg));
                    let page = page_of(seg, ptr);
                    let bs = (*page).block_size as usize;
                    let block: *mut u8 = if align <= 16 { ptr } else { block_of(page, ptr).cast() };
                    let avail = block.addr() + bs - ptr.addr();
                    // Resize in place if it fits and at most half the block would be left over.
                    if new_size <= avail && (new_size >= avail / 2 || avail <= 64) {
                        checks::on_alloc(block, bs, ptr, new_size, false);
                        return ptr;
                    }
                }
            }
            (None, None) => {
                debug_assert!(ptr.addr() % align == 0);
                // SAFETY: `ptr` is a large block with this alignment.
                let q = unsafe { large::realloc(ptr, align, old_size, new_size) };
                if !q.is_null() {
                    return q;
                }
                return unsafe { realloc_to_large(ptr, layout, new_size) };
            }
            (Some(_), None) => return unsafe { realloc_to_large(ptr, layout, new_size) },
            _ => {}
        }
        debug_assert!(Layout::from_size_align(new_size, align).is_ok());
        // SAFETY: the caller guarantees `new_size` with `align` is a valid layout.
        unsafe {
            let new_layout = Layout::from_size_align_unchecked(new_size, align);
            let q = self.alloc(new_layout);
            if !q.is_null() {
                ptr::copy_nonoverlapping(ptr, q, old_size.min(new_size));
                self.dealloc(ptr, layout);
            }
            q
        }
    }
}

/// `realloc` into a new large block (from a class block, or when `large::realloc` could not resize). Growth
/// may take a larger cached mapping (`large::alloc`). Kept out of line: the class-to-class move stays as it was.
#[cold]
#[inline(never)]
unsafe fn realloc_to_large(ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
    let (old_size, align) = (layout.size(), layout.align());
    debug_assert!(route(new_size, align).is_none());
    let q = large::alloc(new_size, align, false, new_size > old_size);
    if !q.is_null() {
        // SAFETY: both blocks are live and distinct; the caller may free `ptr` with `layout`.
        unsafe {
            ptr::copy_nonoverlapping(ptr, q, old_size.min(new_size));
            ZAlloc.dealloc(ptr, layout);
        }
    }
    q
}

#[cold]
unsafe fn dealloc_cold(ptr: *mut u8, size: usize, align: usize) {
    debug_assert!(!ptr.is_null() && ptr.addr() % align == 0);
    match route(size, align) {
        // SAFETY: routed the same way as at allocation.
        Some(_) => unsafe { class_free(ptr, size, align) },
        // SAFETY: a large block.
        None => unsafe { large::free(ptr) },
    }
}

/// Bytes usable at `ptr` (at least the layout's size). For tests.
///
/// # Safety
/// `ptr` is live with `layout`, from `ZAlloc`.
pub unsafe fn usable_size(ptr: *mut u8, layout: Layout) -> usize {
    match route(layout.size(), layout.align()) {
        // SAFETY: by contract.
        Some(_) => unsafe {
            debug_assert!(segment::check_segment(segment_of(ptr)));
            let page = page_of(segment_of(ptr), ptr);
            let block: *mut u8 = if layout.align() <= 16 { ptr } else { block_of(page, ptr).cast() };
            block.addr() + (*page).block_size as usize - ptr.addr()
        },
        // SAFETY: by contract.
        None => unsafe { large::usable(ptr) },
    }
}
