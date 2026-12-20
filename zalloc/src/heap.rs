//! Per-thread heaps.
//!
//! A heap owns segments, and through them pages; each class has a queue of pages with room (`heads`/`tails`)
//! and a list of full pages (`full`). Only the owning thread touches a heap's non-atomic fields. Other threads
//! free into its pages through each page's atomic `thread_free` stack, and set a bit in `hints` when that
//! free lands in a page the owner had set aside as full.
//!
//! Heaps live in mappings that are never unmapped (a pool), so a stale heap pointer read from a segment can
//! always take a hint safely. When a thread ends, a `pthread` key destructor (which glibc runs after every
//! Rust TLS destructor) gives its heap up: empty pages and segments go back, segments with live blocks are
//! abandoned for other threads to adopt, and the heap returns to the pool. Calls after that (from later
//! destructors) use no heap: frees go through `thread_free`, allocations through a locked orphan heap.

use crate::segment::{
    self, ABANDONED_KIND, Block, FULL, Page, Segment, collect, extend, give_segment, page_of, push_remote,
    push_remote_chain, segment_of, seg_push, seg_remove, start_page, take_abandoned, take_segment,
};
use crate::lock::SpinLock;
use crate::os;
use crate::sizes::{NCLASS, RECENT_BINS, SMALL_MAX, block_size};
use core::cell::{Cell, UnsafeCell};
use core::ptr;
use core::sync::atomic::{AtomicU8, AtomicU64, Ordering};

/// Rattle `recent.rt`: up to this many blocks per class are kept by a thread when freeing would be slow.
pub const MOST: u8 = 8;

/// Rattle `local.rt`: a heap gains this many pages, plus one per 4 pages it holds, between sweeps.
const GAINS_PER_SWEEP: usize = 8;
const PAGES_PER_GAIN: usize = 4;

/// After Rattle `local.rt` `size_to_map`: a heap first has to show that it fills segments before it asks for
/// transparent huge pages (one 2 MiB fault instead of 512 small ones, but all 2 MiB resident at once). The
/// first two heaps ask after taking 2 plain segments, later heaps after 4. Unlike Rattle, medium-page
/// segments count and get huge pages too, for every heap: in the web benchmarks most segments are medium
/// (I/O buffers), and leaving them small cost thousands of page faults per run.
const FEWEST_PLAIN: usize = 2;
const MOST_PLAIN: usize = 4;
const LAST_EARLY: usize = 2;

#[repr(C)]
pub struct Heap {
    pub heads: [*mut Page; NCLASS],
    pub tails: [*mut Page; NCLASS],
    pub full: [*mut Page; NCLASS],
    /// Bit `c`: a full page of class `c` got a remote free. Set by any thread.
    pub hints: [AtomicU64; 2],
    pub recent: [*mut Block; RECENT_BINS],
    pub room: [u8; RECENT_BINS],
    pub segs_avail: [*mut Segment; 2],
    pub segs_full: *mut Segment,
    pub until_sweep: usize,
    pub pool_next: *mut Heap,
    /// 1, 2, 3... in the order heaps were first made (kept when a heap is reused).
    pub id: usize,
    /// Segments taken without huge pages, up to `MOST_PLAIN`.
    pub plain: usize,
    /// Blocks this thread freed into one page of another heap, not yet pushed (a batch: one CAS for up to
    /// `BATCH` blocks, since a consumer usually frees a producer's blocks in allocation order).
    pub rb_page: *mut Page,
    pub rb_seg: *mut Segment,
    pub rb_head: *mut Block,
    pub rb_tail: *mut Block,
    pub rb_n: usize,
}

/// Most blocks kept in a remote-free batch before it is pushed. The batch is pushed by a free into another
/// page, by the 32nd block, by this thread's next allocation slow path (`generic`) and at thread exit. A thread
/// that frees remote blocks and then goes idle (neither allocating nor exiting) keeps up to `BATCH - 1` of them,
/// and up to `MOST` per class in its recent bins, so their pages (and segments) stay in use until it wakes up.
const BATCH: usize = 32;

impl Heap {
    const INIT: Heap = Heap {
        heads: [ptr::null_mut(); NCLASS],
        tails: [ptr::null_mut(); NCLASS],
        full: [ptr::null_mut(); NCLASS],
        hints: [const { AtomicU64::new(0) }; 2],
        recent: [ptr::null_mut(); RECENT_BINS],
        room: [MOST; RECENT_BINS],
        segs_avail: [ptr::null_mut(); 2],
        segs_full: ptr::null_mut(),
        until_sweep: GAINS_PER_SWEEP,
        pool_next: ptr::null_mut(),
        id: 0,
        plain: 0,
        rb_page: ptr::null_mut(),
        rb_seg: ptr::null_mut(),
        rb_head: ptr::null_mut(),
        rb_tail: ptr::null_mut(),
        rb_n: 0,
    };
}

pub struct StaticHeap(UnsafeCell<Heap>);
// SAFETY: `EMPTY` and `DEAD` are never written (they own nothing, so no hint targets them, and every slow
// path checks for them before writing); they only serve as sentinels whose queues are empty.
unsafe impl Sync for StaticHeap {}

static EMPTY: StaticHeap = StaticHeap(UnsafeCell::new(Heap::INIT));
static DEAD: StaticHeap = StaticHeap(UnsafeCell::new(Heap::INIT));
/// Serves allocations of threads whose heap is gone (or could not be made).
static ORPHAN: SpinLock<Heap> = SpinLock::new(Heap::INIT);

thread_local! {
    /// Const-initialized and without `Drop`: reading it never allocates or registers a destructor.
    static TLS: Cell<*mut Heap> = const { Cell::new(EMPTY.0.get()) };
}

#[inline(always)]
pub fn tls_heap() -> *mut Heap {
    TLS.with(|c| c.get())
}

#[inline(always)]
fn is_live(h: *mut Heap) -> bool {
    h != EMPTY.0.get() && h != DEAD.0.get()
}

/// A heap that may be written: a thread's live heap, or the orphan (whose lock the caller holds).
#[inline(always)]
fn is_writable(h: *mut Heap) -> bool {
    !h.is_null() && is_live(h)
}

/// Debug-only: `h` owns `p`'s segment and `p` is in use.
#[inline(always)]
unsafe fn owns(h: *mut Heap, p: *mut Page) -> bool {
    debug_assert!(!p.is_null());
    // SAFETY: callers pass a page of a live segment.
    unsafe { (*segment_of(p.cast())).owner.load(Ordering::Relaxed) == h && (*p).in_use }
}

// ---- Heap pool and thread registration

struct Pool {
    free: *mut Heap,
    next: *mut Heap,
    left: usize,
    made: usize,
}
static POOL: SpinLock<Pool> =
    SpinLock::new(Pool { free: ptr::null_mut(), next: ptr::null_mut(), left: 0, made: 0 });
const POOL_CHUNK: usize = 64 << 10;

fn pool_take() -> *mut Heap {
    let mut g = POOL.lock();
    if !g.free.is_null() {
        let h = g.free;
        debug_assert!(h.addr() % core::mem::align_of::<Heap>() == 0);
        // SAFETY: heaps on the free list are reset and unused; the pool lock is held.
        unsafe { g.free = (*h).pool_next };
        return h;
    }
    if g.left == 0 {
        let m = os::map(POOL_CHUNK);
        if m.is_null() {
            return ptr::null_mut();
        }
        g.next = m.cast();
        g.left = POOL_CHUNK / core::mem::size_of::<Heap>();
    }
    let h = g.next;
    // SAFETY: `h` is the next unused, suitably aligned slot of a pool mapping (never unmapped).
    unsafe {
        debug_assert!(h.addr() % core::mem::align_of::<Heap>() == 0);
        h.write(Heap::INIT);
        g.made += 1;
        (*h).id = g.made;
        g.next = h.add(1);
    }
    g.left -= 1;
    h
}

/// # Safety
/// `h` owns nothing anymore and no thread uses it as its heap.
unsafe fn pool_give(h: *mut Heap) {
    debug_assert!(is_live(h) && h != tls_heap());
    // SAFETY: by contract only stray hints may still touch `h`, and those are atomic; reset field by field so
    // the atomics are never written non-atomically.
    unsafe {
        debug_assert!((*h).segs_avail[0].is_null() && (*h).segs_avail[1].is_null() && (*h).segs_full.is_null());
        (*h).heads = [ptr::null_mut(); NCLASS];
        (*h).tails = [ptr::null_mut(); NCLASS];
        (*h).full = [ptr::null_mut(); NCLASS];
        (*h).hints[0].store(0, Ordering::Relaxed);
        (*h).hints[1].store(0, Ordering::Relaxed);
        (*h).recent = [ptr::null_mut(); RECENT_BINS];
        (*h).room = [MOST; RECENT_BINS];
        (*h).segs_avail = [ptr::null_mut(); 2];
        (*h).segs_full = ptr::null_mut();
        (*h).until_sweep = GAINS_PER_SWEEP;
        (*h).plain = 0;
        debug_assert!((*h).rb_page.is_null());
        let mut g = POOL.lock();
        (*h).pool_next = g.free;
        g.free = h;
    }
}

static KEY_STATE: AtomicU8 = AtomicU8::new(0); // 0 none, 1 creating, 2 ready, 3 failed
static KEY: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

fn thread_key() -> Option<libc::pthread_key_t> {
    loop {
        match KEY_STATE.load(Ordering::Acquire) {
            2 => return Some(KEY.load(Ordering::Relaxed)),
            3 => return None,
            0 => {
                if KEY_STATE.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_ok() {
                    let mut k: libc::pthread_key_t = 0;
                    debug_assert_eq!(KEY_STATE.load(Ordering::Relaxed), 1);
                    // SAFETY: plain FFI call with a valid out pointer and an `extern "C"` destructor.
                    let r = unsafe { libc::pthread_key_create(&mut k, Some(thread_exit)) };
                    register_atfork();
                    KEY.store(k, Ordering::Relaxed);
                    KEY_STATE.store(if r == 0 { 2 } else { 3 }, Ordering::Release);
                }
            }
            _ => core::hint::spin_loop(),
        }
    }
}

/// 0 not registered, 1 registering, 2 registered. Separate from `KEY_STATE` (review v2): a fork child resets a
/// `KEY_STATE` of 1 and creates the key again, and must not register the handlers a second time (they would
/// run twice per fork, and `fork_prepare` would wait forever on a lock it took itself).
static ATFORK: AtomicU8 = AtomicU8::new(0);

/// Review F2: hold every global lock across fork() so that a child never inherits a lock held by a thread
/// that does not exist there. Registers once per process image; nobody waits on it.
fn register_atfork() {
    if ATFORK.compare_exchange(0, 1, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
        // SAFETY: FFI; the handlers are `extern "C"` and never allocate.
        unsafe { libc::pthread_atfork(Some(fork_prepare), Some(fork_parent), Some(fork_child)) };
        ATFORK.store(2, Ordering::Release);
    }
}

// Lock order everywhere: ORPHAN -> POOL -> ABANDONED -> SPARES -> CACHE (the last two are only `try_lock`ed on
// normal paths, and none is held while taking an earlier one), so taking them in this order cannot deadlock.
extern "C" fn fork_prepare() {
    // SAFETY: each lock is released by `fork_parent` or `fork_child`, in reverse order.
    unsafe {
        ORPHAN.force_lock();
        POOL.force_lock();
        segment::ABANDONED.force_lock();
        segment::SPARES.force_lock();
        crate::large::CACHE.force_lock();
    }
}

extern "C" fn fork_parent() {
    // SAFETY: `fork_prepare` took all of them on this thread just before fork().
    unsafe {
        crate::large::CACHE.force_unlock();
        segment::SPARES.force_unlock();
        segment::ABANDONED.force_unlock();
        POOL.force_unlock();
        ORPHAN.force_unlock();
    }
}

extern "C" fn fork_child() {
    // A thread that was creating the key does not exist in the child: let the child create it again.
    // (Our handlers ran, so they are registered in the child too, whatever ATFORK read at fork time.)
    let _ = KEY_STATE.compare_exchange(1, 0, Ordering::AcqRel, Ordering::Relaxed);
    ATFORK.store(2, Ordering::Release);
    fork_parent();
}

extern "C" fn thread_exit(arg: *mut libc::c_void) {
    let h = arg.cast::<Heap>();
    debug_assert!(is_live(h) && h == tls_heap());
    // SAFETY: glibc calls this once, on the ending thread, with the heap it registered; the TLS slot still
    // points at it, so this thread is its only user (asserted above).
    unsafe { abandon(h) };
}

#[cold]
fn init_thread_heap() -> *mut Heap {
    let h = pool_take();
    if h.is_null() {
        return h;
    }
    if let Some(k) = thread_key() {
        debug_assert!(is_live(h));
        // SAFETY: FFI; `k` is a created key. glibc's own storage for it never calls our allocator.
        unsafe { libc::pthread_setspecific(k, h.cast()) };
    }
    TLS.with(|c| c.set(h));
    h
}

// ---- Page queues

/// # Safety (all queue helpers)
/// `h` is the caller's own heap (or the orphan heap under its lock), `p` a page it owns.
#[inline]
unsafe fn q_push_front(h: *mut Heap, c: usize, p: *mut Page) {
    // SAFETY: see above; `p` is on no list.
    unsafe {
        debug_assert!(owns(h, p) && !(*p).in_full && (*p).next.is_null() && (*p).prev.is_null());
        (*p).prev = ptr::null_mut();
        (*p).next = (*h).heads[c];
        if (*h).heads[c].is_null() {
            (*h).tails[c] = p;
        } else {
            (*(*h).heads[c]).prev = p;
        }
        (*h).heads[c] = p;
    }
}

unsafe fn q_push_back(h: *mut Heap, c: usize, p: *mut Page) {
    // SAFETY: see above; `p` is on no list.
    unsafe {
        debug_assert!(owns(h, p) && !(*p).in_full && (*p).next.is_null() && (*p).prev.is_null());
        (*p).next = ptr::null_mut();
        (*p).prev = (*h).tails[c];
        if (*h).tails[c].is_null() {
            (*h).heads[c] = p;
        } else {
            (*(*h).tails[c]).next = p;
        }
        (*h).tails[c] = p;
    }
}

unsafe fn q_remove(h: *mut Heap, c: usize, p: *mut Page) {
    // SAFETY: see above; `p` is in queue `c`.
    unsafe {
        debug_assert!(!(*p).in_full);
        if (*p).prev.is_null() {
            debug_assert!((*h).heads[c] == p);
            (*h).heads[c] = (*p).next;
        } else {
            (*(*p).prev).next = (*p).next;
        }
        if (*p).next.is_null() {
            debug_assert!((*h).tails[c] == p);
            (*h).tails[c] = (*p).prev;
        } else {
            (*(*p).next).prev = (*p).prev;
        }
        (*p).next = ptr::null_mut();
        (*p).prev = ptr::null_mut();
    }
}

unsafe fn f_push(h: *mut Heap, c: usize, p: *mut Page) {
    // SAFETY: see above; `p` is on no list.
    unsafe {
        debug_assert!(owns(h, p) && !(*p).in_full && (*p).next.is_null() && (*p).prev.is_null());
        (*p).prev = ptr::null_mut();
        (*p).next = (*h).full[c];
        if !(*h).full[c].is_null() {
            (*(*h).full[c]).prev = p;
        }
        (*h).full[c] = p;
        (*p).in_full = true;
    }
}

unsafe fn f_remove(h: *mut Heap, c: usize, p: *mut Page) {
    // SAFETY: see above; `p` is in full list `c`.
    unsafe {
        debug_assert!((*p).in_full);
        if (*p).prev.is_null() {
            debug_assert!((*h).full[c] == p);
            (*h).full[c] = (*p).next;
        } else {
            (*(*p).prev).next = (*p).next;
        }
        if !(*p).next.is_null() {
            (*(*p).next).prev = (*p).prev;
        }
        (*p).next = ptr::null_mut();
        (*p).prev = ptr::null_mut();
        (*p).in_full = false;
    }
}

#[inline]
unsafe fn page_index(seg: *mut Segment, p: *mut Page) -> usize {
    debug_assert!(p.addr() >= seg.addr() && p.addr() < seg.addr() + segment::HEADER);
    // SAFETY: `p` points into `seg.pages`.
    unsafe { p.offset_from((&raw mut (*seg).pages).cast::<Page>()) as usize }
}

/// Gives an empty page (on no list) back to its segment, and the segment back if it is empty.
///
/// # Safety
/// `h` owns the page; `used == 0`; the page is on no list.
unsafe fn release_page(h: *mut Heap, p: *mut Page) {
    // SAFETY: by contract we own the page and its segment; no block of it is out, so no other thread can
    // reach it; the segment's list membership is ours to change.
    unsafe {
        debug_assert!((*p).in_use && (*p).used == 0 && !(*p).in_full);
        let seg = segment_of(p.cast());
        let i = page_index(seg, p);
        (*p).in_use = false;
        (*seg).fresh_mask &= !(1u32 << i);
        let k = (*seg).is_medium as usize;
        let was_full = (*seg).used_pages == (*seg).page_count;
        (*seg).used_pages -= 1;
        if was_full {
            seg_remove(&raw mut (*h).segs_full, seg);
            seg_push(&raw mut (*h).segs_avail[k], seg);
        }
        if (*seg).used_pages == 0 {
            seg_remove(&raw mut (*h).segs_avail[k], seg);
            (*seg).owner.store(ptr::null_mut(), Ordering::Release);
            give_segment(seg);
        }
    }
}

/// An empty page in a queue: freed unless it is the class's only page.
#[cold]
unsafe fn retire(h: *mut Heap, p: *mut Page) {
    // SAFETY: the caller owns the page, which is in its class queue with `used == 0`.
    unsafe {
        debug_assert!(owns(h, p) && (*p).used == 0 && !(*p).in_full);
        let c = (*p).class as usize;
        if (*h).heads[c] == p && (*h).tails[c] == p {
            return;
        }
        q_remove(h, c, p);
        release_page(h, p);
    }
}

// ---- Allocation

#[inline(always)]
pub unsafe fn alloc_class(h: *mut Heap, c: usize) -> *mut u8 {
    // SAFETY: `h` is this thread's heap (or a sentinel with empty queues, or the orphan under its lock), so
    // its head page, if any, is owned by the caller and `free` holds only free blocks of class `c`.
    unsafe {
        let page = (*h).heads[c];
        if !page.is_null() {
            let b = (*page).free;
            if !b.is_null() {
                debug_assert!((*page).in_use && (*page).class as usize == c);
                (*page).free = (*b).next;
                (*page).used += 1;
                return b.cast();
            }
        }
        alloc_slow(h, c)
    }
}

/// A zeroed block of class `c` for `size` bytes: blocks over 1 KiB are cut untouched from a fresh page's
/// end when possible (Rattle `page.rt`, `cut_zeros`), so no memset and no page touched.
#[inline]
pub unsafe fn alloc_class_zeroed(h: *mut Heap, c: usize, size: usize) -> *mut u8 {
    // SAFETY: as in `alloc_class`; the cut block lies in `capacity..reserved` of a fresh page, never written.
    unsafe {
        let bs = block_size(c);
        if bs > 1024 {
            let page = (*h).heads[c];
            if !page.is_null() && (*page).fresh && (*page).free.is_null() && (*page).capacity < (*page).reserved {
                let b = (*page).start.add((*page).capacity as usize * bs);
                (*page).capacity += 1;
                (*page).used += 1;
                debug_assert!(*b == 0 && *b.add(bs - 1) == 0);
                return b;
            }
        }
        let p = alloc_class(h, c);
        if !p.is_null() {
            ptr::write_bytes(p, 0, size);
        }
        p
    }
}

#[inline(never)]
unsafe fn alloc_slow(h: *mut Heap, c: usize) -> *mut u8 {
    // SAFETY: we dispatch on whether `h` is a real heap; sentinels are never written.
    unsafe {
        debug_assert!(!h.is_null());
        if is_live(h) {
            return generic(h, c);
        }
        if h == EMPTY.0.get() {
            let h2 = init_thread_heap();
            if !h2.is_null() {
                return generic(h2, c);
            }
        }
        orphan_alloc(c)
    }
}

/// Allocation for a thread without a heap: through the orphan heap, under its lock.
#[cold]
fn orphan_alloc(c: usize) -> *mut u8 {
    let _g = ORPHAN.lock();
    let h = ORPHAN.as_ptr();
    // SAFETY: we hold the orphan's lock, so it acts as our own heap for this call.
    unsafe {
        debug_assert!(is_writable(h) && !is_live(tls_heap()));
        let p = (*h).heads[c];
        if !p.is_null() && !(*p).free.is_null() {
            return pop(p);
        }
        generic(h, c)
    }
}

#[inline]
unsafe fn pop(p: *mut Page) -> *mut u8 {
    // SAFETY: the caller owns `p` and `free` is non-null.
    unsafe {
        let b = (*p).free;
        debug_assert!(!b.is_null());
        (*p).free = (*b).next;
        (*p).used += 1;
        b.cast()
    }
}

/// The slow path: recent bin, full-page hints, the queue, adoption, then a new page.
unsafe fn generic(h: *mut Heap, c: usize) -> *mut u8 {
    // SAFETY: `h` is ours (live heap of this thread or the locked orphan); every page reached through its
    // queues is owned by it.
    unsafe {
        debug_assert!(is_writable(h) && (h == tls_heap() || h == ORPHAN.as_ptr()) && c < NCLASS);
        if !(*h).rb_page.is_null() {
            flush_batch(h);
        }
        if c < RECENT_BINS {
            let b = (*h).recent[c];
            if !b.is_null() {
                (*h).recent[c] = (*b).next;
                (*h).room[c] += 1;
                return b.cast();
            }
            (*h).room[c] = MOST;
        }
        let bit = 1u64 << (c & 63);
        if (*h).hints[c >> 6].load(Ordering::Relaxed) & bit != 0 {
            (*h).hints[c >> 6].fetch_and(!bit, Ordering::AcqRel);
            rescan_full(h, c);
        }
        let mut adopted = false;
        loop {
            let mut p = (*h).heads[c];
            while !p.is_null() {
                collect(p);
                if (*p).free.is_null() {
                    extend(p);
                }
                if !(*p).free.is_null() {
                    if (*h).heads[c] != p {
                        q_remove(h, c, p);
                        q_push_front(h, c, p);
                    }
                    return pop(p);
                }
                // No room: set it aside as full, unless a remote free just arrived.
                let next = (*p).next;
                let full = ptr::without_provenance_mut::<Block>(FULL);
                if (*p).thread_free.compare_exchange(ptr::null_mut(), full, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                    q_remove(h, c, p);
                    f_push(h, c, p);
                    p = next;
                }
            }
            // Adopt only when this heap needs a new segment of this kind anyway (review F2 follow-up: adopting
            // eagerly let one short thread hoard every abandoned segment while its peers mapped new ones).
            let k = (block_size(c) > SMALL_MAX) as usize;
            if !adopted && (*h).segs_avail[k].is_null() && ABANDONED_KIND[k].load(Ordering::Relaxed) > 0 {
                adopted = true;
                if adopt_for(h, k) {
                    continue;
                }
            }
            break;
        }
        let p = new_page(h, c);
        if p.is_null() {
            return ptr::null_mut();
        }
        extend(p);
        pop(p)
    }
}

unsafe fn new_page(h: *mut Heap, c: usize) -> *mut Page {
    // SAFETY: `h` is ours; segments on its lists are owned by it.
    unsafe {
        if (*h).until_sweep == 0 {
            sweep(h);
        } else {
            (*h).until_sweep -= 1;
        }
        let bs = block_size(c);
        let medium = bs > SMALL_MAX;
        let k = medium as usize;
        let mut seg = (*h).segs_avail[k];
        if seg.is_null() && ABANDONED_KIND[k].load(Ordering::Relaxed) > 0 && adopt_for(h, k) {
            seg = (*h).segs_avail[k];
        }
        if seg.is_null() {
            seg = take_segment(medium, wants_huge(h));
            if seg.is_null() {
                return ptr::null_mut();
            }
            (*seg).owner.store(h, Ordering::Release);
            seg_push(&raw mut (*h).segs_avail[k], seg);
        }
        debug_assert!((*seg).used_pages < (*seg).page_count && (*seg).owner.load(Ordering::Relaxed) == h);
        let mut i = 0;
        while (*seg).pages[i].in_use {
            i += 1;
        }
        let p = start_page(seg, i, c, bs);
        if (*seg).used_pages == (*seg).page_count {
            seg_remove(&raw mut (*h).segs_avail[k], seg);
            seg_push(&raw mut (*h).segs_full, seg);
        }
        q_push_front(h, c, p);
        p
    }
}

unsafe fn wants_huge(h: *mut Heap) -> bool {
    debug_assert!(is_writable(h));
    // SAFETY: `h` is ours.
    unsafe {
        let needed = if (*h).id <= LAST_EARLY { FEWEST_PLAIN } else { MOST_PLAIN };
        if (*h).plain >= needed {
            return true;
        }
        (*h).plain += 1;
        false
    }
}

/// Full pages of class `c` whose `FULL` bit a remote free cleared go back to the queue.
unsafe fn rescan_full(h: *mut Heap, c: usize) {
    // SAFETY: `h` is ours and so are its full pages.
    unsafe {
        debug_assert!(is_writable(h) && c < NCLASS);
        let mut p = (*h).full[c];
        while !p.is_null() {
            let next = (*p).next;
            if (*p).thread_free.load(Ordering::Acquire).addr() & FULL == 0 {
                f_remove(h, c, p);
                collect(p);
                if (*p).used == 0 && !(*h).heads[c].is_null() {
                    release_page(h, p);
                } else {
                    q_push_back(h, c, p);
                }
            }
            p = next;
        }
    }
}

/// Rattle `local.rt` `sweep_if_due`: picks up full pages that others freed into, frees pages that others
/// emptied, and adopts an abandoned segment if there is one.
unsafe fn sweep(h: *mut Heap) {
    debug_assert!(is_writable(h));
    // SAFETY: `h` is ours.
    unsafe {
        (*h).hints[0].store(0, Ordering::Relaxed);
        (*h).hints[1].store(0, Ordering::Relaxed);
        let mut left = 0usize;
        for c in 0..NCLASS {
            if !(*h).full[c].is_null() {
                rescan_full(h, c);
            }
            let mut p = (*h).heads[c];
            while !p.is_null() {
                let next = (*p).next;
                collect(p);
                if (*p).used == 0 && !((*h).heads[c] == p && (*h).tails[c] == p) {
                    q_remove(h, c, p);
                    release_page(h, p);
                } else {
                    left += 1;
                }
                p = next;
            }
            let mut p = (*h).full[c];
            while !p.is_null() {
                left += 1;
                p = (*p).next;
            }
        }
        for k in 0..2 {
            if ABANDONED_KIND[k].load(Ordering::Relaxed) > 0 {
                reap(h, k, 4);
            }
        }
        (*h).until_sweep = GAINS_PER_SWEEP + left / PAGES_PER_GAIN;
    }
}

// ---- Adoption of abandoned segments

/// Adopts abandoned segments of kind `k` (oldest first) until one with live blocks is kept; segments that
/// other threads emptied meanwhile are released on the way (at most 16 looked at). True if one was kept.
unsafe fn adopt_for(h: *mut Heap, k: usize) -> bool {
    debug_assert!(is_writable(h) && k < 2);
    // SAFETY: `h` is ours; `take_abandoned` hands over ownership.
    unsafe {
        for _ in 0..16 {
            let s = take_abandoned(h, k);
            if s.is_null() {
                return false;
            }
            if adopt_pages(h, s) {
                reap(h, k, 8);
                return true;
            }
        }
        false
    }
}

/// Looks at up to `n` of the oldest abandoned segments of kind `k`: empty ones (all blocks freed by other
/// threads since) are given back, the others go back on the list. Keeps segments that no thread needs from
/// staying mapped behind ones that are still in use (FIFO order alone would starve them).
unsafe fn reap(h: *mut Heap, k: usize, n: usize) {
    debug_assert!(is_writable(h) && k < 2);
    // SAFETY: `take_abandoned` makes `h` the owner; `settle` collects and gives back empty pages; a segment
    // with live blocks is abandoned again with its pages on no queue (as `abandon` leaves them).
    unsafe {
        let n = n.min(ABANDONED_KIND[k].load(Ordering::Relaxed));
        for _ in 0..n {
            let s = take_abandoned(h, k);
            if s.is_null() {
                return;
            }
            if settle(s) {
                segment::abandon_segment(s);
            }
        }
    }
}

/// Collects every page of a segment the caller just took over and frees its empty pages; gives the segment
/// back if nothing is left. True if pages with live blocks remain (their queue links are untouched: null).
unsafe fn settle(seg: *mut Segment) -> bool {
    // SAFETY: the caller owns `seg` (taken from the abandoned list), so its page fields are ours.
    unsafe {
        for i in 0..(*seg).page_count {
            let p = (&raw mut (*seg).pages).cast::<Page>().add(i);
            if !(*p).in_use {
                continue;
            }
            debug_assert!(!(*p).in_full && (*p).next.is_null() && (*p).prev.is_null());
            collect(p);
            if (*p).used == 0 {
                (*p).in_use = false;
                (*seg).fresh_mask &= !(1u32 << i);
                (*seg).used_pages -= 1;
            }
        }
        if (*seg).used_pages == 0 {
            (*seg).owner.store(ptr::null_mut(), Ordering::Release);
            give_segment(seg);
            return false;
        }
        true
    }
}

/// Takes the pages of a segment that `h` now owns into its queues. False if it was empty and given back.
unsafe fn adopt_pages(h: *mut Heap, seg: *mut Segment) -> bool {
    // SAFETY: `take_abandoned` made `h` the owner under the lock that the abandoning thread released after
    // its last write, so all page fields are ours and current; the segment is on no list.
    unsafe {
        if !settle(seg) {
            return false;
        }
        for i in 0..(*seg).page_count {
            let p = (&raw mut (*seg).pages).cast::<Page>().add(i);
            if (*p).in_use {
                q_push_back(h, (*p).class as usize, p);
            }
        }
        if (*seg).used_pages == (*seg).page_count {
            seg_push(&raw mut (*h).segs_full, seg);
        } else {
            seg_push(&raw mut (*h).segs_avail[(*seg).is_medium as usize], seg);
        }
        true
    }
}

// ---- Freeing

/// Frees a block (its start, not an interior pointer) of a small or medium page.
///
/// # Safety
/// The caller may free `block`, which no one uses anymore.
#[inline(always)]
pub unsafe fn free_block(block: *mut Block) {
    // SAFETY: the block is live, so its segment and page are mapped and initialized. Only the owner thread
    // sets `owner` to itself, so if it reads as `h` we are the owner and may use the page's plain fields.
    unsafe {
        let seg = segment_of(block.cast());
        let page = page_of(seg, block.cast());
        let h = tls_heap();
        if (*seg).owner.load(Ordering::Relaxed) == h && !(*page).in_full {
            debug_assert!((*page).in_use && (*page).used > 0);
            (*block).next = (*page).free;
            (*page).free = block;
            (*page).used -= 1;
            if (*page).used == 0 {
                retire(h, page);
            }
            return;
        }
        free_slow(h, seg, page, block);
    }
}

#[inline(never)]
unsafe fn free_slow(h: *mut Heap, seg: *mut Segment, page: *mut Page, block: *mut Block) {
    // SAFETY: as in `free_block`.
    unsafe {
        debug_assert!(segment::check_segment(seg)); // no owner-only reads before the owner check (review F5)
        if (*seg).owner.load(Ordering::Relaxed) == h {
            free_into_full(h, page, block);
        } else {
            free_other(h, seg, page, block);
        }
    }
}

/// A free into our own page that we set aside as full.
unsafe fn free_into_full(h: *mut Heap, page: *mut Page, block: *mut Block) {
    // SAFETY: we own the page; recent bins hold blocks that still count as used in their pages.
    unsafe {
        debug_assert!(is_live(h) && owns(h, page) && (*page).in_full);
        let c = (*page).class as usize;
        if c < RECENT_BINS {
            if (*h).room[c] > 0 {
                (*block).next = (*h).recent[c];
                (*h).recent[c] = block;
                (*h).room[c] -= 1;
                return;
            }
            flush_recent(h, c);
        }
        free_owned(h, page, block);
    }
}

/// A free into a page we own, bypassing the recent bins.
unsafe fn free_owned(h: *mut Heap, page: *mut Page, block: *mut Block) {
    // SAFETY: we own the page and may free `block`.
    unsafe {
        debug_assert!(owns(h, page) && (*page).used > 0);
        let c = (*page).class as usize;
        if (*page).in_full {
            f_remove(h, c, page);
            collect(page);
            q_push_back(h, c, page);
        }
        (*block).next = (*page).free;
        (*page).free = block;
        (*page).used -= 1;
        if (*page).used == 0 {
            retire(h, page);
        }
    }
}

/// Gives back a recent bin's blocks and closes it (Rattle: "a ninth free gives them all back").
unsafe fn flush_recent(h: *mut Heap, c: usize) {
    // SAFETY: the bin's blocks are ours to free; each still counts as used in its page.
    unsafe {
        debug_assert!(is_live(h) && c < RECENT_BINS);
        let mut b = (*h).recent[c];
        (*h).recent[c] = ptr::null_mut();
        (*h).room[c] = 0;
        while !b.is_null() {
            let next = (*b).next;
            let seg = segment_of(b.cast());
            let page = page_of(seg, b.cast());
            if (*seg).owner.load(Ordering::Relaxed) == h {
                free_owned(h, page, b);
            } else {
                batch_remote(h, seg, page, b);
            }
            b = next;
        }
    }
}

/// A free into a page of another heap, of an abandoned segment, or from a thread without a heap.
unsafe fn free_other(h: *mut Heap, seg: *mut Segment, page: *mut Page, block: *mut Block) {
    // SAFETY: we may free `block`, which keeps its page and segment alive until it is pushed; `class` is
    // fixed while any block of the page is out.
    unsafe {
        // No adoption of an abandoned segment on free (review F1/F4): a thread that mostly frees would become a
        // sink whose adopted pages are never collected. Allocating threads adopt (`generic`, `sweep`).
        // No reads of owner-only fields (`used`, `in_use`) here: we are not the owner (review F5).
        debug_assert!((*seg).owner.load(Ordering::Relaxed) != h);
        // Blocks of abandoned segments (no owner) skip the recent bins: kept there they would pin a segment
        // that no thread uses.
        if is_live(h) && !(*seg).owner.load(Ordering::Relaxed).is_null() {
            let c = (*page).class as usize;
            if c < RECENT_BINS {
                if (*h).room[c] > 0 {
                    (*block).next = (*h).recent[c];
                    (*h).recent[c] = block;
                    (*h).room[c] -= 1;
                    return;
                }
                flush_recent(h, c);
            }
        }
        if is_live(h) {
            batch_remote(h, seg, page, block);
        } else if !push_remote(seg, page, block) {
            free_last_abandoned(seg, page, block, block);
        }
    }
}

/// The last live blocks of an abandoned segment (`push_remote_chain` declined them): take the segment off the
/// abandoned list, put them back, and give the segment back if it is now empty (else abandon it again). If a
/// heap adopted it meanwhile, just push them.
#[cold]
#[inline(never)]
unsafe fn free_last_abandoned(seg: *mut Segment, page: *mut Page, head: *mut Block, tail: *mut Block) {
    // SAFETY: we still hold the chain's blocks, so `seg` stays mapped until we publish them; after
    // `take_abandoned_seg` we own it (off the list, no owner) and `settle` may collect and release it.
    unsafe {
        if segment::take_abandoned_seg(seg) {
            segment::push_chain_raw(seg, page, head, tail, ptr::null_mut());
            if settle(seg) {
                segment::abandon_segment(seg);
            }
        } else {
            let owner = (*seg).owner.load(Ordering::Acquire);
            segment::push_chain_raw(seg, page, head, tail, owner);
        }
    }
}

/// Adds a block of another heap's page to this heap's remote-free batch; a block of a different page, or a
/// full batch, pushes the batch first.
#[inline]
unsafe fn batch_remote(h: *mut Heap, seg: *mut Segment, page: *mut Page, block: *mut Block) {
    // SAFETY: `h` is our live heap; the batch's blocks are ours to free and keep their page in use.
    unsafe {
        debug_assert!(is_live(h));
        if (*h).rb_page == page {
            (*block).next = (*h).rb_head;
            (*h).rb_head = block;
            (*h).rb_n += 1;
            if (*h).rb_n >= BATCH {
                flush_batch(h);
            }
            return;
        }
        flush_batch(h);
        (*block).next = ptr::null_mut();
        (*h).rb_page = page;
        (*h).rb_seg = seg;
        (*h).rb_head = block;
        (*h).rb_tail = block;
        (*h).rb_n = 1;
    }
}

/// Pushes the remote-free batch, if any.
#[inline]
unsafe fn flush_batch(h: *mut Heap) {
    // SAFETY: `h` is our live heap; see `batch_remote`.
    unsafe {
        if !(*h).rb_page.is_null() {
            let (seg, page, head, tail) = ((*h).rb_seg, (*h).rb_page, (*h).rb_head, (*h).rb_tail);
            let n = (*h).rb_n;
            (*h).rb_page = ptr::null_mut();
            (*h).rb_n = 0;
            if !push_remote_chain(seg, page, head, tail, n) {
                free_last_abandoned(seg, page, head, tail);
            }
        }
    }
}

// ---- Thread exit

unsafe fn abandon(h: *mut Heap) {
    TLS.with(|c| c.set(DEAD.0.get()));
    // SAFETY: called once on the ending thread; `h` is its heap and no other thread writes its plain fields.
    unsafe {
        debug_assert!(is_live(h));
        for c in 0..RECENT_BINS {
            flush_recent(h, c);
        }
        flush_batch(h);
        let lists = [&raw mut (*h).segs_avail[0], &raw mut (*h).segs_avail[1], &raw mut (*h).segs_full];
        for list in lists {
            while !(*list).is_null() {
                let seg = *list;
                seg_remove(list, seg);
                for i in 0..(*seg).page_count {
                    let p = (&raw mut (*seg).pages).cast::<Page>().add(i);
                    if !(*p).in_use {
                        continue;
                    }
                    collect(p);
                    (*p).in_full = false;
                    (*p).next = ptr::null_mut();
                    (*p).prev = ptr::null_mut();
                    if (*p).used == 0 {
                        (*p).in_use = false;
                        (*seg).fresh_mask &= !(1u32 << i);
                        (*seg).used_pages -= 1;
                    }
                }
                if (*seg).used_pages == 0 {
                    (*seg).owner.store(ptr::null_mut(), Ordering::Release);
                    give_segment(seg);
                } else {
                    segment::abandon_segment(seg);
                }
            }
        }
        pool_give(h);
    }
}

/// For tests: whether the calling thread has a live heap.
pub fn has_heap() -> bool {
    is_live(tls_heap())
}


/// Per class: (pages in the queue, pages in the full list, blocks out, blocks those pages can hold), for
/// the calling thread's heap. Diagnostics only.
#[doc(hidden)]
pub fn census() -> [(usize, usize, usize, usize); NCLASS] {
    let mut out = [(0, 0, 0, 0); NCLASS];
    let h = tls_heap();
    if !is_live(h) {
        return out;
    }
    debug_assert!(h == tls_heap());
    // SAFETY: `h` is this thread's heap and we only read it.
    unsafe {
        for c in 0..NCLASS {
            for (list, slot) in [((*h).heads[c], 0), ((*h).full[c], 1)] {
                let mut p = list;
                while !p.is_null() {
                    if slot == 0 { out[c].0 += 1 } else { out[c].1 += 1 }
                    out[c].2 += (*p).used as usize;
                    out[c].3 += (*p).reserved as usize;
                    p = (*p).next;
                }
            }
        }
    }
    out
}
