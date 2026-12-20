//! The workloads under mimalloc (C library via the `mimalloc` crate), the reference to beat.
use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

fn main() {
    zalloc::workloads::bench_main("mimalloc");
}
