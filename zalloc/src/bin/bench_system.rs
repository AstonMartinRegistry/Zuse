//! The workloads under `std::alloc::System` (glibc malloc here), the baseline.
use std::alloc::System;

#[global_allocator]
static GLOBAL: System = System;

fn main() {
    zalloc::workloads::bench_main("system");
}
