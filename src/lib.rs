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
pub mod route;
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

/// Literal search and integer formatting with upstream implementations.
#[cfg(feature = "ztext")]
pub mod ztext {
    pub use crate::find::{Finder, ShortFinder};
    pub use crate::text::{parse_fixed, ByteMatcher};
    pub use aho_corasick;
    pub use memchr;
    pub use upstream_itoa as itoa;
}

/// Bounded Zuse line reading and upstream byte utilities.
#[cfg(feature = "zio")]
pub mod zio {
    pub use bstr;
    pub use bytes;
    pub use zuse_byte_lines::{ByteLines, VisitError};
}

/// Zuse sorting and pagination alongside upstream iterator selection.
#[cfg(feature = "zsort")]
pub mod zsort {
    pub use crate::sort::{by_u64, copy_by_u64, page_by};
    pub use itertools;
}

#[cfg(feature = "ztext")]
mod text;
#[cfg(feature = "zcompute")]
pub mod zcompute;
#[cfg(feature = "zstats")]
pub mod zstats;
#[cfg(feature = "zsystem")]
pub mod zsystem;
#[cfg(feature = "ztoken")]
pub mod ztoken;

/// Adaptive string aggregation into caller-owned standard hash maps.
#[cfg(feature = "zmap")]
pub mod zmap {
    pub use str_aggregate::{aggregate, aggregate_borrowed};

    /// Sum nonnegative values by string, returning None on u64 overflow.
    /// Start with borrowed probes. Reconsider after 32 items, then every
    /// 512 items. Allocate directly on entry when most keys were new.
    pub fn sum_by_key<'a>(
        items: impl IntoIterator<Item = (&'a str, u64)>,
    ) -> Option<std::collections::HashMap<String, u64>> {
        let mut iter = items.into_iter().fuse();
        let mut out =
            std::collections::HashMap::<String, u64>::with_capacity(iter.size_hint().0.min(512));
        let mut probe = true;
        let mut block = 32;
        loop {
            let before = out.len();
            for _ in 0..block {
                let Some((key, v)) = iter.next() else {
                    return Some(out);
                };
                if probe {
                    if let Some(total) = out.get_mut(key) {
                        *total = total.checked_add(v)?;
                    } else {
                        out.insert(key.to_owned(), v);
                    }
                } else {
                    let total = out.entry(key.to_owned()).or_default();
                    *total = total.checked_add(v)?;
                }
            }
            probe = out.len() - before <= block / 2;
            block = 512;
        }
    }
}

/// Upstream codecs. Enable either codec alone or both with zcompress.
#[cfg(any(feature = "zlz4", feature = "zbase64"))]
pub mod zcompress {
    #[cfg(feature = "zbase64")]
    pub use base64_simd as base64;
    #[cfg(feature = "zlz4")]
    pub use lz4_flex::block as lz4;
}

/// Validation choices for complete buffers. The detailed error is simdutf8's
/// own error type. Use the boolean check only if no error position is needed.
#[cfg(feature = "zutf8")]
pub mod zutf8 {
    pub use simdutf8::compat::from_utf8;
    pub use smoothutf8::verify;
}

#[cfg(feature = "zglob")]
pub mod zglob;
#[cfg(feature = "zimage")]
pub mod zimage;

#[cfg(feature = "phase3")]
mod bytesort_candidate;

#[cfg(feature = "phase3")]
mod decimal_candidate;

#[cfg(feature = "phase3")]
mod search_candidate;

#[cfg(feature = "phase3")]
mod utf8_candidate;

/// Research candidates for local comparison. See docs/samples/phase-three.
#[cfg(feature = "phase3")]
pub mod phase3 {
    pub use super::bytesort_candidate::append_sorted_bytes;
    pub use super::decimal_candidate::append_u32_lines;
    pub use super::search_candidate::AdaptiveSet;
    pub use super::utf8_candidate::verify_field;
}

#[cfg(feature = "phase3")]
#[doc = include_str!("../docs/ROUTING.md")]
pub mod routing;
