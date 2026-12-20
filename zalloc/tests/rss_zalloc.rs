//! Memory-bounded tests under `zalloc::ZAlloc`, alone in their own process so RSS readings are meaningful.
mod common;

#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

#[allow(dead_code)]
const WEB_GOLDEN: [u64; 3] = common::WEB_GOLDEN;

#[allow(dead_code)]
mod suite {
    #[allow(unused_imports)]
    use super::GLOBAL;
    #[allow(dead_code)]
    const WEB_GOLDEN: [u64; 3] = super::WEB_GOLDEN;
    crate::extra_suite!(GLOBAL);
    pub use extra::rss_bounded_serial;
}

fn main() {
    suite::rss_bounded_serial();
    println!("rss_bounded ... ok");
}
