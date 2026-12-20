//! The workloads under `zalloc::ZAlloc`.
#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

fn main() {
    zalloc::workloads::bench_main("zalloc");
    if std::env::var_os("ZALLOC_STATS").is_some() {
        eprintln!("{:?}", zalloc::stats());
    }
}
