//! Memory from the host: `mmap`, `munmap`, `mremap`, `madvise`. Nothing here allocates.

use core::ptr;

pub const OS_PAGE: usize = 4096;

/// Fresh anonymous memory (all zeros), or null.
pub fn map(len: usize) -> *mut u8 {
    debug_assert!(len > 0 && len % OS_PAGE == 0);
    // SAFETY: an anonymous private mapping at an address the kernel picks touches no existing memory.
    let p = unsafe {
        libc::mmap(
            ptr::null_mut(),
            len,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE,
            -1,
            0,
        )
    };
    if p == libc::MAP_FAILED { ptr::null_mut() } else { p.cast() }
}

/// # Safety
/// `p..p+len` must be a whole range this module mapped, with nothing in it still in use.
pub unsafe fn unmap(p: *mut u8, len: usize) {
    debug_assert!(p.addr() % OS_PAGE == 0 && len % OS_PAGE == 0);
    // SAFETY: by the caller's contract the range is ours and unused.
    let r = unsafe { libc::munmap(p.cast(), len) };
    debug_assert_eq!(r, 0);
}

/// `len` bytes aligned to `align` (a power of two, at least a page), or null.
pub fn map_aligned(len: usize, align: usize) -> *mut u8 {
    debug_assert!(align.is_power_of_two() && align >= OS_PAGE && len % OS_PAGE == 0);
    let p = map(len);
    if p.is_null() || p.addr() % align == 0 {
        return p;
    }
    // SAFETY: we just mapped `p..p+len` and nothing uses it.
    unsafe { unmap(p, len) };
    let Some(over) = len.checked_add(align) else { return ptr::null_mut() };
    let p = map(over);
    if p.is_null() {
        return p;
    }
    let front = (align - p.addr() % align) % align;
    let back = over - front - len;
    // SAFETY: both trimmed pieces are page-aligned parts of the mapping we just made, outside the part we keep.
    unsafe {
        debug_assert!(front % OS_PAGE == 0 && back % OS_PAGE == 0);
        if front > 0 {
            unmap(p, front);
        }
        if back > 0 {
            unmap(p.add(front + len), back);
        }
        p.add(front)
    }
}

/// Grows or shrinks a mapping, possibly moving it. Null on failure (the old mapping is then intact).
///
/// # Safety
/// `p..p+old` must be a whole mapping made by this module.
pub unsafe fn remap(p: *mut u8, old: usize, new: usize) -> *mut u8 {
    debug_assert!(p.addr() % OS_PAGE == 0 && old % OS_PAGE == 0 && new % OS_PAGE == 0);
    // SAFETY: by the caller's contract `p..p+old` is one mapping of ours; MAYMOVE never clobbers other mappings.
    let q = unsafe { libc::mremap(p.cast(), old, new, libc::MREMAP_MAYMOVE) };
    if q == libc::MAP_FAILED { ptr::null_mut() } else { q.cast() }
}

/// Tells the host it may drop the pages' contents (they read as zeros afterwards).
///
/// # Safety
/// The range must be ours and hold nothing anyone still needs.
pub unsafe fn purge(p: *mut u8, len: usize) {
    debug_assert!(p.addr() % OS_PAGE == 0 && len % OS_PAGE == 0);
    // SAFETY: by the caller's contract the contents are dead.
    unsafe { libc::madvise(p.cast(), len, libc::MADV_DONTNEED) };
}
