//! The suites under `System` (glibc), the baseline: pins the golden checksums every allocator must match.
mod common;
use std::alloc::System;

#[global_allocator]
static GLOBAL: System = System;

#[allow(dead_code)]
const WEB_GOLDEN: [u64; 3] = common::WEB_GOLDEN;

global_suite!(GLOBAL);
extra_suite!(GLOBAL);
