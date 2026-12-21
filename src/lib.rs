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

/// Experimental typed JSON parsing with the Zuse scanner for serde_json 1.0.157.
///
/// Enable `zjson-parse` and switch only the calls you want to measure. This
/// parser uses its own error type and the upstream default feature set.
/// Your application's serde_json settings do not propagate to it.
///
/// ```
/// use serde::Deserialize;
/// #[derive(Deserialize)]
/// struct Issue<'a> {
///     title: &'a str,
///     number: u64,
/// }
/// let data = br#"{"title":"Search","number":7,"labels":["ui"]}"#;
/// let issue: Issue<'_> = zuse::zjson_parse::from_slice(data)?;
/// assert_eq!((issue.title, issue.number), ("Search", 7));
/// # Ok::<(), zuse::zjson_parse::Error>(())
/// ```
#[cfg(feature = "zjson-parse")]
pub mod zjson_parse {
    pub use zuse_json_parser::{from_slice, Error, Result};
}
