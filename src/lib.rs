//! Zuse performance utilities. All APIs are opt-in.
//!
//! ```
//! let mut rows = [(3, "a"), (1, "b"), (3, "c")];
//! zuse::sort::by_u64(&mut rows, |row| row.0);
//! assert_eq!(rows, [(1, "b"), (3, "a"), (3, "c")]);
//! ```
#![forbid(unsafe_code)]
pub mod find;
pub mod itoa;
pub mod sort;
pub mod stats;

#[cfg(feature = "zjson")]
#[path = "../zjson/pointer.rs"]
pub mod zjson;
