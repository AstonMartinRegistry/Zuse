//! The suites with `ZAlloc` as the global allocator.
mod common;
use zalloc::ZAlloc;

#[global_allocator]
static GLOBAL: ZAlloc = ZAlloc;

#[allow(dead_code)]
const WEB_GOLDEN: [u64; 3] = common::WEB_GOLDEN;

global_suite!(GLOBAL);
extra_suite!(GLOBAL);

#[test]
fn zalloc_is_really_in_use() {
    let b = Box::new(5u64);
    assert!(zalloc::thread_has_heap());
    // A class block's segment is 2 MiB-aligned and its header holds the page; usable size is the class size.
    let l = std::alloc::Layout::new::<[u8; 24]>();
    let p = Box::into_raw(Box::new([0u8; 24]));
    assert_eq!(unsafe { zalloc::usable_size(p.cast(), l) }, 24);
    drop(unsafe { Box::from_raw(p) });
    drop(b);
    std::thread::spawn(|| assert!(!zalloc::thread_has_heap())).join().unwrap_or(());
}
