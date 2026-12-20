//! The `debug-checks` feature: canaries after each block, double-free detection, and validation of freed
//! pointers. Without the feature every hook is an empty inline function.

#[cfg(feature = "debug-checks")]
mod imp {
    use crate::segment::{Page, Segment, check_segment};

    const CANARY: u8 = 0xC5;
    const CANARY_LEN: usize = 16;
    const TAG: usize = 0xDEAD_F4EE_0BAD_B10C;
    /// Bytes of the size record at the end of a block (written when the block has room after the request).
    const REC: usize = 4;

    /// Whether bytes `from..to` after `p` are all canaries (at most `CANARY_LEN` of them are checked).
    ///
    /// # Safety
    /// The range is inside a live block.
    unsafe fn canaries_ok(p: *mut u8, from: usize, to: usize) -> bool {
        // SAFETY: by contract.
        unsafe { (from..to.min(from + CANARY_LEN)).all(|i| p.add(i).read() == CANARY) }
    }

    fn die(msg: &str) -> ! {
        // SAFETY: write(2) of a valid buffer, then abort; neither allocates.
        unsafe {
            libc::write(2, msg.as_ptr().cast(), msg.len());
            libc::abort();
        }
    }

    /// After a block of class size `bs` starting at `block` is handed out as `p` with `size` bytes.
    ///
    /// # Safety
    /// The block is live and owned by the caller.
    pub unsafe fn on_alloc(block: *mut u8, bs: usize, p: *mut u8, size: usize, fresh: bool) {
        // SAFETY: all writes are inside the block (`p + size <= block + bs`).
        unsafe {
            if fresh && bs >= 16 {
                let w = block.add(8).cast::<usize>();
                if w.read() == TAG ^ block.addr() {
                    w.write(0);
                }
            }
            let avail = block.addr() + bs - p.addr();
            let end = if avail >= size + REC { avail - REC } else { avail };
            for i in size..end.min(size + CANARY_LEN) {
                p.add(i).write(CANARY);
            }
            if end < avail {
                // The requested size, in the block's last bytes (v3: canaries and layout checks use the real size).
                p.add(end).cast::<u32>().write_unaligned(size as u32);
            }
        }
    }

    /// Before a block is freed.
    ///
    /// # Safety
    /// `seg`/`page` are the segment and page found for `p`.
    /// A size that differs from the one recorded at allocation (or in-place `realloc`) is reported as a layout
    /// mismatch, not as an overflow; the canaries are checked after the size the block really has.
    pub unsafe fn on_free(seg: *mut Segment, page: *mut Page, block: *mut u8, p: *mut u8, size: usize, align: usize) {
        // SAFETY: we only read and write inside the page's reserved range, after checking it.
        unsafe {
            if !check_segment(seg) {
                die("zalloc: free of a pointer that is not in a segment\n");
            }
            if !(*page).in_use {
                die("zalloc: free into a page that is not in use (double free or foreign pointer)\n");
            }
            let bs = (*page).block_size as usize;
            let start = (*page).start.addr();
            if block.addr() < start
                || (block.addr() - start) % bs != 0
                || (block.addr() - start) / bs >= (*page).reserved as usize
            {
                die("zalloc: free of a pointer that is not a block start\n");
            }
            // (No check that the layout routes to the page's class: `realloc` shrinks in place by up to half,
            // so a block's size may route to a smaller class than its page. The size record covers it.)
            let _ = align;
            let avail = block.addr() + bs - p.addr();
            let overflow = "zalloc: canary overwritten after the end of a block (buffer overflow)\n";
            if avail >= size + REC {
                let end = avail - REC;
                let rec = p.add(end).cast::<u32>().read_unaligned() as usize;
                if rec != size {
                    // An intact record of another size (its canaries in place): allocated with that size.
                    if rec <= end && canaries_ok(p, rec, end) {
                        die("zalloc: dealloc size does not match the size the block was allocated with\n");
                    }
                    die(overflow);
                }
                if !canaries_ok(p, size, end) {
                    die(overflow);
                }
            } else if !canaries_ok(p, size, avail) {
                die(overflow);
            }
            if bs >= 16 {
                let w = block.add(8).cast::<usize>();
                if w.read() == TAG ^ block.addr() {
                    die("zalloc: double free\n");
                }
                w.write(TAG ^ block.addr());
            }
        }
    }
}

#[cfg(not(feature = "debug-checks"))]
mod imp {
    use crate::segment::{Page, Segment};
    #[inline(always)]
    pub unsafe fn on_alloc(_: *mut u8, _: usize, _: *mut u8, _: usize, _: bool) {}
    #[inline(always)]
    pub unsafe fn on_free(_: *mut Segment, _: *mut Page, _: *mut u8, _: *mut u8, _: usize, _: usize) {}
}

pub use imp::*;

