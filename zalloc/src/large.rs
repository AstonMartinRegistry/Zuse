//! Blocks over `MAX_CLASS_SIZE` (or aligned over 4 KiB): each is its own mapping, with a 16-byte header
//! just before the block that records the mapping. `realloc` uses `mremap`, so a growing `Vec` moves by page
//! table, not by copy. A few freed mappings are cached for reuse to avoid `mmap`/`munmap` churn.

use crate::lock::SpinLock;
use crate::os::{self, OS_PAGE};
use core::ptr;

#[repr(C)]
struct Header {
    base: *mut u8,
    len: usize,
}
const HDR: usize = core::mem::size_of::<Header>();
const _: () = assert!(HDR == 16);

/// Freed mappings up to this size are cached, up to `CACHE_TOTAL` bytes in `CACHE_SLOTS` slots.
const CACHE_ONE: usize = 16 << 20;
const CACHE_TOTAL: usize = 64 << 20;
const CACHE_SLOTS: usize = 16;

pub(crate) struct Cache {
    slots: [(*mut u8, usize); CACHE_SLOTS],
    total: usize,
}
pub(crate) static CACHE: SpinLock<Cache> = SpinLock::new(Cache { slots: [(ptr::null_mut(), 0); CACHE_SLOTS], total: 0 });

#[inline]
fn offset_for(align: usize) -> usize {
    align.max(HDR)
}

fn round_page(n: usize) -> Option<usize> {
    Some(n.checked_add(OS_PAGE - 1)? & !(OS_PAGE - 1))
}

/// The smallest cached mapping of `need..=most` bytes, if any. Its pages are already faulted in, which is
/// what makes reuse worth it (a fresh mapping costs one page fault per 4 KiB written: `Vec` growth past
/// 128 KiB was 2x slower than mimalloc on the held-out `vecgrow`, all of it in the kernel).
///
/// `most` is `4 * need` only for growth (`realloc`, where the next doublings fill the rest in place) and
/// `2 * need` for a new block: a 4 MiB block in a resident 16 MiB mapping was 4x RSS (review v2, `amp`).
fn from_cache(need: usize, most: usize) -> Option<(*mut u8, usize)> {
    let mut g = CACHE.try_lock()?;
    let mut best = usize::MAX;
    for i in 0..CACHE_SLOTS {
        let len = g.slots[i].1;
        if len >= need && len <= most && (best == usize::MAX || len < g.slots[best].1) {
            best = i;
        }
    }
    if best == usize::MAX {
        return None;
    }
    let s = g.slots[best];
    g.slots[best] = (ptr::null_mut(), 0);
    g.total -= s.1;
    Some(s)
}

/// Most bytes a cached mapping may have for a block that needs `need`.
#[inline]
fn most_for(need: usize, growth: bool) -> usize {
    if growth { need.saturating_mul(4) } else { need.saturating_mul(2) }
}

/// A new large block. `growth`: it replaces a smaller block being reallocated, so a larger cached mapping
/// is welcome (see [`from_cache`]).
pub fn alloc(size: usize, align: usize, zero: bool, growth: bool) -> *mut u8 {
    if align <= OS_PAGE {
        let off = offset_for(align);
        let Some(need) = size.checked_add(off).and_then(round_page) else { return ptr::null_mut() };
        if need > isize::MAX as usize {
            return ptr::null_mut();
        }
        let (base, len, cached) = match from_cache(need, most_for(need, growth)) {
            Some((b, l)) => (b, l, true),
            None => {
                let b = os::map(need);
                if b.is_null() {
                    return b;
                }
                (b, need, false)
            }
        };
        // SAFETY: the mapping has `len >= size + off` bytes; `off >= 16` leaves room for the header, which
        // is 8-aligned since `base + off` is aligned to at least 16.
        unsafe {
            let p = base.add(off);
            debug_assert!(p.addr() % align == 0 && off + size <= len);
            p.sub(HDR).cast::<Header>().write(Header { base, len });
            if zero && cached {
                ptr::write_bytes(p, 0, size);
            }
            p
        }
    } else {
        let Some(len) = size.checked_add(align).and_then(|n| n.checked_add(HDR)).and_then(round_page) else {
            return ptr::null_mut();
        };
        if len > isize::MAX as usize {
            return ptr::null_mut();
        }
        let base = os::map(len);
        if base.is_null() {
            return base;
        }
        // SAFETY: `len >= size + align + HDR`, so aligning `base + HDR` up stays inside with `size` bytes after.
        unsafe {
            let p = base.add(HDR).map_addr(|a| (a + align - 1) & !(align - 1));
            debug_assert!(p.addr() - base.addr() + size <= len && p.addr() - base.addr() >= HDR);
            p.sub(HDR).cast::<Header>().write(Header { base, len });
            p
        }
    }
}

/// # Safety
/// `p` came from [`alloc`] (or [`realloc`]) and is not used after this.
pub unsafe fn free(p: *mut u8) {
    // SAFETY: by contract the header before `p` is ours and describes the whole mapping.
    unsafe {
        let Header { base, len } = p.sub(HDR).cast::<Header>().read();
        debug_assert!(base.addr() < p.addr() && p.addr() < base.addr() + len);
        if len <= CACHE_ONE && !cfg!(zalloc_tsan) {
            if let Some(mut g) = CACHE.try_lock() {
                if g.total + len <= CACHE_TOTAL {
                    if let Some(i) = g.slots.iter().position(|s| s.0.is_null()) {
                        g.slots[i] = (base, len);
                        g.total += len;
                        return;
                    }
                }
            }
        }
        os::unmap(base, len);
    }
}

/// Usable bytes from `p` to the end of its mapping.
///
/// # Safety
/// `p` came from [`alloc`].
pub unsafe fn usable(p: *mut u8) -> usize {
    debug_assert!(p.addr() % HDR == 0);
    // SAFETY: by contract the header is ours.
    unsafe {
        let h = p.sub(HDR).cast::<Header>().read();
        debug_assert!(h.base.addr() < p.addr() && h.len % OS_PAGE == 0);
        h.base.addr() + h.len - p.addr()
    }
}

/// Resizes by `mremap` when the alignment allows (it is kept by the fixed offset from a page-aligned base);
/// null if it can't, in which case `p` is untouched.
///
/// # Safety
/// `p` came from [`alloc`] with alignment `align` and holds `old_size` bytes; `new_size` is what the caller
/// will treat as the size.
pub unsafe fn realloc(p: *mut u8, align: usize, old_size: usize, new_size: usize) -> *mut u8 {
    // TSan builds (RUSTFLAGS --cfg zalloc_tsan): no mremap and no mapping cache, as TSan does not intercept
    // mremap and would report reused addresses as races (review F6).
    if align > OS_PAGE || cfg!(zalloc_tsan) {
        return ptr::null_mut();
    }
    // SAFETY: by contract the header is ours; mremap moves the whole mapping, keeping `off`.
    unsafe {
        let Header { base, len } = p.sub(HDR).cast::<Header>().read();
        let off = p.addr() - base.addr();
        let Some(need) = new_size.checked_add(off).and_then(round_page) else { return ptr::null_mut() };
        if need > isize::MAX as usize {
            return ptr::null_mut();
        }
        if need == len || (need < len && need >= len / 2) {
            // Fits, and at most half would be left over: keep the mapping (the header keeps its real length).
            return p;
        }
        if need > len {
            // Growth: a cached mapping (already faulted in) plus a copy beats mremap's fresh pages.
            if let Some((nb, nlen)) = from_cache(need, most_for(need, true)) {
                let np = nb.add(off);
                debug_assert!(np.addr() % align == 0 && off + new_size <= nlen && off + old_size <= len);
                // Only the caller's bytes, not the rest of the old mapping (review v2).
                ptr::copy_nonoverlapping(p, np, old_size.min(new_size));
                np.sub(HDR).cast::<Header>().write(Header { base: nb, len: nlen });
                free(p);
                return np;
            }
        }
        let nb = os::remap(base, len, need);
        if nb.is_null() {
            return nb;
        }
        let np = nb.add(off);
        debug_assert!(np.addr() % align == 0);
        np.sub(HDR).cast::<Header>().write(Header { base: nb, len: need });
        np
    }
}
