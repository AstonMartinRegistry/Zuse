#![forbid(unsafe_code)]
//! Accumulate borrowed string inputs into a standard hash map.
//!
//! The owned path switches between direct entry and borrowed lookup on blocks
//! of 512 items. The borrowed path always uses direct entry. The caller owns
//! the map, its capacity and its hash builder.
//!
//! ```
//! use std::collections::HashMap;
//! let mut totals = HashMap::<String, usize>::new();
//! str_aggregate::aggregate(&mut totals, [("雪", 2), ("雪", 1), ("sun", 5)],
//!     |n| n, |total, n| *total += n);
//! assert_eq!(totals["雪"], 3);
//! ```
use std::borrow::Borrow;
use std::collections::{hash_map::Entry, HashMap};
use std::hash::{BuildHasher, Hash};

/// Merge pairs in order. On a new key, insert `init(payload)`. For an
/// existing key, call `update(&mut value, payload)`. Matching uses exact
/// string equality. The first stored key remains in the map.
///
/// Use `String` or `Box<str>` keys. A custom key's conversion must preserve
/// the source text and its hash/equality must agree with `Borrow<str>`.
/// Use [aggregate_borrowed] for a map that can retain input slices.
/// Each call starts with direct entry, so pass a full iterator when possible.
/// A panic in a callback leaves prior updates in place.
pub fn aggregate<'a, K, V, T, S>(
    map: &mut HashMap<K, V, S>,
    items: impl IntoIterator<Item = (&'a str, T)>,
    mut init: impl FnMut(T) -> V,
    mut update: impl FnMut(&mut V, T),
) where
    K: Borrow<str> + Eq + Hash + for<'b> From<&'b str>,
    S: BuildHasher,
{
    const BLOCK: usize = 512;
    let mut iter = items.into_iter().fuse();
    let mut probe = false;
    loop {
        let before = map.len();
        for _ in 0..BLOCK {
            let Some((key, payload)) = iter.next() else {
                return;
            };
            if probe {
                if let Some(value) = map.get_mut(key) {
                    update(value, payload);
                } else {
                    map.insert(K::from(key), init(payload));
                }
            } else {
                match map.entry(K::from(key)) {
                    Entry::Occupied(mut e) => update(e.get_mut(), payload),
                    Entry::Vacant(e) => {
                        e.insert(init(payload));
                    }
                }
            }
        }
        probe = map.len() - before < BLOCK / 2;
    }
}

/// Merge in order using the same callback semantics as [aggregate].
/// Keys borrow from input buffers that must remain alive while used.
/// The first slice for each key is retained, including pre-existing keys.
pub fn aggregate_borrowed<'a, V, T, S: BuildHasher>(
    map: &mut HashMap<&'a str, V, S>,
    items: impl IntoIterator<Item = (&'a str, T)>,
    mut init: impl FnMut(T) -> V,
    mut update: impl FnMut(&mut V, T),
) {
    for (k, payload) in items {
        match map.entry(k) {
            Entry::Occupied(mut e) => update(e.get_mut(), payload),
            Entry::Vacant(e) => {
                e.insert(init(payload));
            }
        }
    }
}
