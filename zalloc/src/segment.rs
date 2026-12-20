//! Segments (2 MiB, 2 MiB-aligned) and the pages in them, plus the global lists that segments move through
//! when no heap owns them: spares (empty) and abandoned (live blocks, thread ended).
//!
//! A segment holds either 32 small pages of 64 KiB or 4 medium pages of 512 KiB. Its header (this struct)
//! sits in the first 4 KiB, so page 0 starts at `HEADER` and every page start is 4 KiB-aligned. Masking a
//! block's address finds its segment, and a shift finds its page.
//!
//! Each page has three kinds of free blocks (the free-list sharding idea from the mimalloc paper, adapted):
//! `free`, which the owner allocates from and frees to; `thread_free`, an atomic stack that other threads
//! push to; and blocks never cut yet (`capacity..reserved`), which are still the host's zeros if `fresh`.

use crate::heap::Heap;
use crate::lock::SpinLock;
use crate::os;
use core::ptr;
use core::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

pub const SEGMENT: usize = 2 << 20;
pub const HEADER: usize = 4096;
/// Whether segments may ask for transparent huge pages (see NOTES: off, it did not help here).
const HUGE_PAGES: bool = false;
pub const SMALL_SHIFT: usize = 16;
pub const MEDIUM_SHIFT: usize = 18;
pub const MAX_PAGES: usize = SEGMENT >> SMALL_SHIFT;
const MAGIC: usize = 0x5A5E_6A11_0C5E_6000;

/// A page's blocks are cut (linked into `free`) up to the next multiple of this, so the host's pages are
/// touched one at a time (Rattle `page.rt`, `EXTENSION`).
const EXTENSION: usize = 4096;

pub struct Block {
    pub next: *mut Block,
}

/// `thread_free`'s low bit: the owner put the page in its full list, and the next remote free tells it.
pub const FULL: usize = 1;

#[repr(C)]
pub struct Page {
    // Owner-only fields.
    pub free: *mut Block,
    /// Blocks out of `free` and not yet cut: allocated, in some thread's recent bin, or in `thread_free`.
    pub used: u32,
    /// Blocks cut so far.
    pub capacity: u32,
    /// Blocks that fit.
    pub reserved: u32,
    pub block_size: u32,
    pub class: u8,
    pub in_use: bool,
    pub in_full: bool,
    /// The uncut end is still the host's zeros.
    pub fresh: bool,
    pub start: *mut u8,
    pub next: *mut Page,
    pub prev: *mut Page,
    // Shared: other threads push freed blocks here. Low bit = FULL.
    pub thread_free: AtomicPtr<Block>,
}

#[repr(C)]
pub struct Segment {
    pub magic: usize,
    /// The heap that owns it, or null while it is abandoned, spare, or being given up.
    pub owner: AtomicPtr<Heap>,
    pub page_shift: usize,
    pub page_count: usize,
    pub used_pages: usize,
    /// Pages whose memory has never been written (bit per page).
    pub fresh_mask: u32,
    /// Guarded by `ABANDONED`'s lock.
    pub abandoned: bool,
    /// While abandoned: blocks that were live when it was abandoned, and how many of them other threads have
    /// freed since. A hint only (see `abandoned_last`): the free that brings `ab_freed` to `ab_live` gives the
    /// segment back at once instead of leaving it mapped until a heap reaps it. It can miss (review v2: 452 of
    /// 1500 rounds with 8 racing freers): a free that read a non-null owner, or that was counted before a reap
    /// re-abandoned the segment, lands in `thread_free` uncounted, and the count never reaches `ab_live`. Such
    /// a segment is empty but stays abandoned until an allocating heap reaps it (`sweep`, `adopt_for`): bounded
    /// by the abandoned list, not a leak, and not "released by its last free" in every case.
    pub ab_live: AtomicUsize,
    pub ab_freed: AtomicUsize,
    pub is_medium: bool,
    pub next: *mut Segment,
    pub prev: *mut Segment,
    pub pages: [Page; MAX_PAGES],
}

const _: () = assert!(core::mem::size_of::<Segment>() <= HEADER);

/// The segment an address would belong to (pure address arithmetic; dereferencing the result needs `p` to
/// be in a live small/medium page).
#[inline(always)]
pub fn segment_of(p: *mut u8) -> *mut Segment {
    p.map_addr(|a| a & !(SEGMENT - 1)).cast()
}

/// # Safety
/// `seg` must be a live segment and `p` a pointer into it.
#[inline(always)]
pub unsafe fn page_of(seg: *mut Segment, p: *mut u8) -> *mut Page {
    // SAFETY: by contract `seg` is a live, initialized segment header and `p` lies inside it, so the index is
    // below `page_count <= MAX_PAGES`.
    unsafe {
        let i = (p.addr() - seg.addr()) >> (*seg).page_shift;
        debug_assert!(i < (*seg).page_count);
        (&raw mut (*seg).pages).cast::<Page>().add(i)
    }
}

/// The start of the block that `p` points into (for over-aligned blocks whose pointer may be inside).
///
/// # Safety
/// `page` must be in use and `p` inside one of its cut blocks.
#[inline]
pub unsafe fn block_of(page: *mut Page, p: *mut u8) -> *mut Block {
    // SAFETY: by contract `page` is initialized and `p` lies in `start..start+capacity*block_size`.
    unsafe {
        let start = (*page).start.addr();
        debug_assert!(p.addr() >= start);
        let off = (p.addr() - start) % (*page).block_size as usize;
        p.map_addr(|a| a - off).cast()
    }
}

/// Initializes a segment header in freshly obtained memory.
///
/// # Safety
/// `seg` must be a `SEGMENT`-aligned mapping of `SEGMENT` bytes that no one else uses.
pub unsafe fn init_segment(seg: *mut Segment, medium: bool, fresh: bool) {
    debug_assert!(seg.addr() % SEGMENT == 0);
    let shift = if medium { MEDIUM_SHIFT } else { SMALL_SHIFT };
    let count = SEGMENT >> shift;
    // SAFETY: the header area is ours (contract) and large enough (const assert above). Fields are written
    // through raw places, without forming a reference to uninitialized memory.
    unsafe {
        debug_assert!(!seg.is_null() && count <= MAX_PAGES);
        (*seg).magic = MAGIC;
        (&raw mut (*seg).owner).write(AtomicPtr::new(ptr::null_mut()));
        (*seg).page_shift = shift;
        (*seg).page_count = count;
        (*seg).used_pages = 0;
        (*seg).fresh_mask = if fresh { u32::MAX } else { 0 };
        (*seg).abandoned = false;
        (&raw mut (*seg).ab_live).write(AtomicUsize::new(0));
        (&raw mut (*seg).ab_freed).write(AtomicUsize::new(0));
        (*seg).is_medium = medium;
        (*seg).next = ptr::null_mut();
        (*seg).prev = ptr::null_mut();
        for i in 0..count {
            let page = (&raw mut (*seg).pages).cast::<Page>().add(i);
            let start = if i == 0 { seg.cast::<u8>().add(HEADER) } else { seg.cast::<u8>().add(i << shift) };
            page.write(Page {
                free: ptr::null_mut(),
                used: 0,
                capacity: 0,
                reserved: 0,
                block_size: 0,
                class: 0,
                in_use: false,
                in_full: false,
                fresh: false,
                start,
                next: ptr::null_mut(),
                prev: ptr::null_mut(),
                thread_free: AtomicPtr::new(ptr::null_mut()),
            });
        }
    }
}

/// # Safety
/// `seg` must be a valid segment (debug builds check its magic).
#[inline]
pub unsafe fn check_segment(seg: *mut Segment) -> bool {
    debug_assert!(seg.addr() % SEGMENT == 0);
    // SAFETY: by contract the header is mapped.
    unsafe { (*seg).magic == MAGIC }
}

/// Sets up page `i` of an owned segment for blocks of class `class`.
///
/// # Safety
/// The caller owns `seg` and page `i` is not in use.
pub unsafe fn start_page(seg: *mut Segment, i: usize, class: usize, block_size: usize) -> *mut Page {
    // SAFETY: by contract the segment is ours, initialized, and `i < page_count`.
    unsafe {
        debug_assert!(i < (*seg).page_count);
        let page = (&raw mut (*seg).pages).cast::<Page>().add(i);
        debug_assert!(!(*page).in_use);
        let end = seg.addr() + ((i + 1) << (*seg).page_shift);
        let room = end - (*page).start.addr();
        (*page).free = ptr::null_mut();
        (*page).used = 0;
        (*page).capacity = 0;
        (*page).reserved = (room / block_size) as u32;
        (*page).block_size = block_size as u32;
        (*page).class = class as u8;
        (*page).in_use = true;
        (*page).in_full = false;
        (*page).fresh = (*seg).fresh_mask & (1 << i) != 0;
        (*page).next = ptr::null_mut();
        (*page).prev = ptr::null_mut();
        (*page).thread_free.store(ptr::null_mut(), Ordering::Relaxed);
        (*seg).used_pages += 1;
        debug_assert!((*page).reserved >= 1);
        page
    }
}

/// Cuts more blocks from the uncut end into `free` (which must be empty).
///
/// # Safety
/// The caller owns the page, which is in use, and `free` is null.
pub unsafe fn extend(page: *mut Page) {
    // SAFETY: by contract we own the page; the blocks written are in `capacity..reserved`, inside the page
    // and not handed out, so writing their link words is ours to do.
    unsafe {
        debug_assert!((*page).in_use && (*page).free.is_null());
        let bs = (*page).block_size as usize;
        let first = (*page).capacity as usize;
        let room = (*page).reserved as usize - first;
        if room == 0 {
            return;
        }
        let start = (*page).start;
        let next = start.addr() + first * bs;
        let left = ((EXTENSION - 1 - next % EXTENSION) / bs + 1).min(room);
        (*page).capacity = (first + left) as u32;
        let mut list: *mut Block = ptr::null_mut();
        let mut k = first + left;
        while k > first {
            k -= 1;
            let b = start.add(k * bs).cast::<Block>();
            (*b).next = list;
            list = b;
        }
        (*page).free = list;
    }
}

/// Moves blocks that other threads freed into `free`. Also clears `FULL`.
///
/// # Safety
/// The caller owns the page, which is in use.
#[inline]
pub unsafe fn collect(page: *mut Page) {
    // SAFETY: by contract we own the page. The swap (Acquire) pairs with each pusher's Release CAS, so the
    // links they wrote are visible; each pushed block was counted in `used` and is now ours alone.
    unsafe {
        if (*page).thread_free.load(Ordering::Relaxed).is_null() {
            return;
        }
        let w = (*page).thread_free.swap(ptr::null_mut(), Ordering::Acquire);
        let head = w.map_addr(|a| a & !FULL);
        if head.is_null() {
            return;
        }
        let mut n = 1u32;
        let mut tail = head;
        while !(*tail).next.is_null() {
            debug_assert!(n <= (*page).capacity);
            tail = (*tail).next;
            n += 1;
        }
        (*tail).next = (*page).free;
        (*page).free = head;
        debug_assert!((*page).used >= n);
        (*page).used -= n;
    }
}

/// Pushes a block freed by a thread that doesn't own its page (see [`push_remote_chain`]). False if it did not
/// push because the segment is abandoned and this is its last live block: the caller then reclaims it.
///
/// # Safety
/// `block` is a live block of `page` in `seg` (the caller had the right to free it) and is no longer used.
#[inline]
pub unsafe fn push_remote(seg: *mut Segment, page: *mut Page, block: *mut Block) -> bool {
    // SAFETY: forwarded contract, a chain of one block.
    unsafe { push_remote_chain(seg, page, block, block, 1) }
}

/// Pushes a chain `head ..= tail` of `n` blocks of one page, freed by a thread that doesn't own it, with one
/// CAS. If the owner had set the page aside as full, the push clears `FULL` and sets a hint bit in the owner
/// heap. Returns false, without pushing, if the segment is abandoned and these were its last live blocks
/// (`abandoned_last`): the caller still holds them, so the segment stays mapped, and reclaims it.
///
/// The owner and class are read *before* the push: once the blocks are published the owner may collect them,
/// empty the page and unmap the segment, so nothing in the segment may be touched after the CAS.
///
/// # Safety
/// Every block of the chain is a live block of `page` in `seg` that the caller may free, linked through `next`.
#[inline]
pub unsafe fn push_remote_chain(seg: *mut Segment, page: *mut Page, head: *mut Block, tail: *mut Block, n: usize) -> bool {
    debug_assert!(segment_of(head.cast()) == seg && segment_of(tail.cast()) == seg && n > 0);
    // SAFETY: until the CAS succeeds the blocks keep their page in use (they count in `used`, which only the
    // owner lowers after collecting them), so the header reads are of live memory; `class` is fixed while a
    // block is out. Heaps are never unmapped, so a possibly stale owner pointer can take the hint.
    unsafe {
        let owner = (*seg).owner.load(Ordering::Acquire);
        if owner.is_null() && abandoned_last(seg, n) {
            return false;
        }
        push_chain_raw(seg, page, head, tail, owner);
        true
    }
}

/// Whether freeing `n` more blocks of abandoned `seg` frees its last live ones (a hint: a segment may be adopted
/// meanwhile, and frees that raced with its abandonment are not counted; whoever acts on it re-checks).
///
/// # Safety
/// The caller holds a live block of `seg`.
#[inline]
unsafe fn abandoned_last(seg: *mut Segment, n: usize) -> bool {
    // SAFETY: a live block keeps the segment mapped; the counters are atomics.
    unsafe {
        let live = (*seg).ab_live.load(Ordering::Relaxed);
        if live == 0 {
            return false;
        }
        let before = (*seg).ab_freed.fetch_add(n, Ordering::Relaxed);
        before < live && before + n >= live
    }
}

/// The CAS push of a chain onto `page.thread_free`, plus the hint to `owner` (read by the caller before).
///
/// # Safety
/// As [`push_remote_chain`]; `owner` was read from `seg` before this call.
#[inline]
pub unsafe fn push_chain_raw(seg: *mut Segment, page: *mut Page, head: *mut Block, tail: *mut Block, owner: *mut Heap) {
    debug_assert!(head.addr() % 8 == 0 && segment_of(head.cast()) == seg);
    // SAFETY: by contract; nothing in the segment is read after the CAS except through `owner` (a heap).
    unsafe {
        let class = (*page).class as usize;
        let tf = &(*page).thread_free;
        let mut old = tf.load(Ordering::Relaxed);
        loop {
            (*tail).next = old.map_addr(|a| a & !FULL);
            match tf.compare_exchange_weak(old, head, Ordering::Release, Ordering::Relaxed) {
                Ok(_) => break,
                Err(x) => old = x,
            }
        }
        if old.addr() & FULL != 0 && !owner.is_null() {
            (*owner).hints[class >> 6].fetch_or(1 << (class & 63), Ordering::Release);
        }
    }
}

// ---- Segment lists (intrusive, doubly linked through `next`/`prev`)

/// # Safety
/// `s` is on no list and the caller has the right to modify `*head`'s list.
pub unsafe fn seg_push(head: *mut *mut Segment, s: *mut Segment) {
    // SAFETY: by contract the list and `s` are ours to modify.
    unsafe {
        debug_assert!((*s).next.is_null() && (*s).prev.is_null() && *head != s);
        (*s).next = *head;
        (*s).prev = ptr::null_mut();
        if !(*head).is_null() {
            (**head).prev = s;
        }
        *head = s;
    }
}

/// # Safety
/// `s` is on the list at `head`, which the caller may modify.
pub unsafe fn seg_remove(head: *mut *mut Segment, s: *mut Segment) {
    // SAFETY: by contract `s` is linked in this list.
    unsafe {
        if (*s).prev.is_null() {
            debug_assert!(*head == s);
            *head = (*s).next;
        } else {
            (*(*s).prev).next = (*s).next;
        }
        if !(*s).next.is_null() {
            (*(*s).next).prev = (*s).prev;
        }
        (*s).next = ptr::null_mut();
        (*s).prev = ptr::null_mut();
    }
}

// ---- Abandoned segments

/// Abandoned segments, one list per kind (0 small, 1 medium). New ones go to the front; adopters take the
/// oldest from the back, because old segments are the likeliest to have been emptied by remote frees.
pub struct Abandoned {
    pub first: [*mut Segment; 2],
    pub last: [*mut Segment; 2],
}
pub static ABANDONED: SpinLock<Abandoned> =
    SpinLock::new(Abandoned { first: [ptr::null_mut(); 2], last: [ptr::null_mut(); 2] });
pub static ABANDONED_COUNT: AtomicUsize = AtomicUsize::new(0);
/// Per kind; read without the lock as a hint.
pub static ABANDONED_KIND: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

/// Counters for `zalloc::stats()`: segments mapped from / unmapped to the host, taken from spares.
pub static SEG_MAPPED: AtomicUsize = AtomicUsize::new(0);
pub static SEG_UNMAPPED: AtomicUsize = AtomicUsize::new(0);
pub static SEG_REUSED: AtomicUsize = AtomicUsize::new(0);

/// (spares kept now, their learned limit)
pub fn spare_counts() -> (usize, usize) {
    let g = SPARES.lock();
    (g.count, g.limit)
}

/// Leaves a segment with live blocks for other threads to adopt.
///
/// # Safety
/// The caller owns `seg`, which is on no list, and has reset every page's queue state.
pub unsafe fn abandon_segment(seg: *mut Segment) {
    let mut g = ABANDONED.lock();
    // SAFETY: we own `seg`; under the lock the list is ours to modify. The Release store, and the lock release
    // after it, publish our page writes to whoever adopts it under the same lock.
    unsafe {
        debug_assert!(!(*seg).abandoned && (*seg).used_pages > 0);
        let k = (*seg).is_medium as usize;
        let mut live = 0usize;
        for i in 0..(*seg).page_count {
            let p = &raw const (*seg).pages[i];
            if (*p).in_use {
                live += (*p).used as usize;
            }
        }
        (*seg).ab_freed.store(0, Ordering::Relaxed);
        (*seg).ab_live.store(live, Ordering::Relaxed);
        (*seg).owner.store(ptr::null_mut(), Ordering::Release);
        (*seg).abandoned = true;
        seg_push(&raw mut g.first[k], seg);
        if g.last[k].is_null() {
            g.last[k] = seg;
        }
        ABANDONED_KIND[k].fetch_add(1, Ordering::Relaxed);
    }
    ABANDONED_COUNT.fetch_add(1, Ordering::Relaxed);
}

/// Takes `seg` off the abandoned list if it is still there (true); its owner stays null and the caller owns it.
///
/// # Safety
/// The caller holds a live block of `seg`.
pub unsafe fn take_abandoned_seg(seg: *mut Segment) -> bool {
    let mut g = ABANDONED.lock();
    // SAFETY: the live block keeps `seg` mapped; under the lock `abandoned` and the lists are stable.
    unsafe {
        if !(*seg).abandoned {
            return false;
        }
        let k = (*seg).is_medium as usize;
        if g.last[k] == seg {
            g.last[k] = (*seg).prev;
        }
        seg_remove(&raw mut g.first[k], seg);
        (*seg).abandoned = false;
        (*seg).ab_live.store(0, Ordering::Relaxed);
        ABANDONED_KIND[k].fetch_sub(1, Ordering::Relaxed);
        ABANDONED_COUNT.fetch_sub(1, Ordering::Relaxed);
        true
    }
}

/// Takes the oldest abandoned segment of kind `k` (0 small, 1 medium) for `heap`, or null if there is none.
///
/// # Safety
/// `heap` is the caller's live heap (or the orphan under its lock).
pub unsafe fn take_abandoned(heap: *mut Heap, k: usize) -> *mut Segment {
    debug_assert!(k < 2);
    let mut g = ABANDONED.lock();
    // SAFETY: under the lock, `abandoned` and the lists are stable; a segment on a list has no owner.
    unsafe {
        let s = g.last[k];
        if s.is_null() {
            return ptr::null_mut();
        }
        debug_assert!((*s).abandoned && (*s).next.is_null());
        g.last[k] = (*s).prev;
        seg_remove(&raw mut g.first[k], s);
        (*s).abandoned = false;
        (*s).ab_live.store(0, Ordering::Relaxed);
        debug_assert!((*s).owner.load(Ordering::Relaxed).is_null());
        (*s).owner.store(heap, Ordering::Relaxed);
        ABANDONED_KIND[k].fetch_sub(1, Ordering::Relaxed);
        ABANDONED_COUNT.fetch_sub(1, Ordering::Relaxed);
        s
    }
}

// ---- Spare segments (Rattle `vacant.rt`: a learned number of empty segments is kept)

/// At most this many (128 MiB of address space).
const SPARE_MOST: usize = 64;
/// Of the spares, at most this many (64 MiB) keep their touched pages resident; the others are purged
/// (`MADV_DONTNEED`) before they are kept, so a learned limit costs address space, not RSS (v3: the limit grows
/// with thread churn, and up to 64 resident spares were the 40-58 MiB growth in the frozen `rss_zalloc` gate).
/// A purged spare still saves the `mmap`/`munmap` pair, and reads as zeros (its pages count as fresh again).
const RESIDENT_MOST: usize = 32;
/// A round lasts this many times the limit, in takes and keeps.
const ROUND: usize = 16;

pub struct Spares {
    /// Lists by `kind * 2 + purged` (kind 0 small, 1 medium, as last used): a resident spare is reused for the
    /// same kind first, so the pages it already has resident are the ones touched again.
    first: [*mut Segment; 4],
    list_count: [usize; 4],
    count: usize,
    limit: usize,
    /// How many were unmapped and not needed again since.
    given_up: usize,
    steps: usize,
    fewest: usize,
}

pub(crate) static SPARES: SpinLock<Spares> = SpinLock::new(Spares {
    first: [ptr::null_mut(); 4],
    list_count: [0; 4],
    count: 0,
    limit: 1,
    given_up: 0,
    steps: 0,
    fewest: 0,
});

impl Spares {
    fn resident(&self) -> usize {
        self.list_count[0] + self.list_count[2]
    }

    /// # Safety
    /// `s` is an unowned, unused segment on no list.
    unsafe fn put(&mut self, s: *mut Segment, list: usize) {
        // SAFETY: by contract.
        unsafe { seg_push(&raw mut self.first[list], s) };
        self.list_count[list] += 1;
        self.count += 1;
    }

    fn take(&mut self, list: usize) -> *mut Segment {
        let s = self.first[list];
        if !s.is_null() {
            // SAFETY: a spare is unowned, unused, and on this list, which we hold.
            unsafe { seg_remove(&raw mut self.first[list], s) };
            self.list_count[list] -= 1;
            self.count -= 1;
        }
        s
    }

    /// Ends a round: segments that stayed unused all round are unmapped (purged ones first), and the limit
    /// drops by as many.
    fn step(&mut self) {
        self.steps += 1;
        self.fewest = self.fewest.min(self.count);
        if self.steps >= ROUND * self.limit {
            let drop = self.fewest;
            for _ in 0..drop {
                let list = [1, 3, 0, 2].into_iter().find(|&l| !self.first[l].is_null()).unwrap_or(0);
                let s = self.take(list);
                debug_assert!(!s.is_null());
                // SAFETY: `count >= fewest`, so the lists have this many; spares are unowned and unused.
                unsafe { os::unmap(s.cast(), SEGMENT) };
                SEG_UNMAPPED.fetch_add(1, Ordering::Relaxed);
            }
            self.limit = (self.limit - drop.min(self.limit - 1)).max(1);
            self.steps = 0;
            self.fewest = self.count;
        }
    }
}

/// An empty segment, initialized for small or medium pages, or null if the host refuses. With `huge`, a
/// fresh mapping is advised to use a transparent huge page *before* its first byte is touched (once a 4 KiB
/// page has been faulted into a 2 MiB range, the kernel only gives that range small pages).
pub fn take_segment(medium: bool, huge: bool) -> *mut Segment {
    if let Some(mut g) = SPARES.try_lock() {
        let m = medium as usize;
        // Resident spares first (same kind, then the other), then purged ones.
        let order = [m * 2, (1 - m) * 2, m * 2 + 1, (1 - m) * 2 + 1];
        if let Some(list) = order.into_iter().find(|&l| !g.first[l].is_null()) {
            let s = g.take(list);
            g.step();
            drop(g);
            SEG_REUSED.fetch_add(1, Ordering::Relaxed);
            debug_assert!(!s.is_null() && s.addr() % SEGMENT == 0);
            // SAFETY: we just took the spare off the list; no one else references it. A purged one reads as
            // zeros (private anonymous memory after MADV_DONTNEED), so its pages are fresh.
            unsafe { init_segment(s, medium, list & 1 == 1) };
            return s;
        }
        if g.given_up > 0 {
            g.given_up -= 1;
            g.limit = (g.limit + 1).min(SPARE_MOST);
        }
        g.step();
    }
    let s = os::map_aligned(SEGMENT, SEGMENT).cast::<Segment>();
    SEG_MAPPED.fetch_add(1, Ordering::Relaxed);
    if !s.is_null() {
        debug_assert!(s.addr() % SEGMENT == 0);
        if HUGE_PAGES && huge {
            // SAFETY: the mapping is ours and untouched; MADV_HUGEPAGE changes no contents.
            unsafe { libc::madvise(s.cast(), SEGMENT, libc::MADV_HUGEPAGE) };
        }
        // SAFETY: fresh mapping of the right size and alignment.
        unsafe { init_segment(s, medium, true) };
    }
    s
}

/// Keeps an empty segment for reuse (resident, or purged once `RESIDENT_MOST` are resident), or unmaps it.
///
/// # Safety
/// The segment has no used pages, no owner, is on no list, and nothing references it.
pub unsafe fn give_segment(seg: *mut Segment) {
    // SAFETY: by contract the segment is ours alone until it is on a spare list.
    unsafe {
        debug_assert!((*seg).used_pages == 0 && (*seg).owner.load(Ordering::Relaxed).is_null());
        debug_assert!((*seg).next.is_null() && (*seg).prev.is_null());
        let k = (*seg).is_medium as usize;
        let mut purge = false;
        if let Some(mut g) = SPARES.try_lock() {
            if g.count < g.limit {
                if g.resident() < RESIDENT_MOST {
                    g.put(seg, k * 2);
                    g.step();
                    return;
                }
                purge = true;
            } else {
                g.given_up += 1;
                g.step();
            }
        }
        if purge {
            // Outside the lock: the segment is still ours alone. The header page stays (rewritten on reuse).
            os::purge(seg.cast::<u8>().add(HEADER), SEGMENT - HEADER);
            if let Some(mut g) = SPARES.try_lock() {
                if g.count < g.limit {
                    g.put(seg, k * 2 + 1);
                    g.step();
                    return;
                }
            }
        }
        SEG_UNMAPPED.fetch_add(1, Ordering::Relaxed);
        os::unmap(seg.cast(), SEGMENT);
    }
}
