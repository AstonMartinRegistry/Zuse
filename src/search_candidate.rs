//! Experimental boolean search for repeated queries over short records.
//! This index borrows patterns and performs no search-time allocation.
#![forbid(unsafe_code)]

struct Entry<'a> {
    pattern: &'a [u8],
    offset: usize,
    next: u8,
}

/// Case-sensitive byte substring search. Construct once per set of 1–255
/// literals each 2–128 bytes long. Rejected sets return None. The index
/// uses 64 KiB plus one entry per pattern. No Unicode or regex semantics.
pub(crate) struct PairSet<'a> {
    heads: Box<[u8]>,
    entries: Vec<Entry<'a>>,
    common_first: Option<u8>,
    shortest: usize,
}

fn key(a: u8, b: u8) -> usize {
    usize::from(u16::from_le_bytes([a, b]))
}

fn supported(patterns: &[&[u8]]) -> bool {
    (1..=255).contains(&patterns.len()) && patterns.iter().all(|p| (2..=128).contains(&p.len()))
}

/// Boolean substring search for 1–255 nonempty literals of 2–128 bytes each.
/// Returns None for unsupported sets. Tries packed aho-corasick through eleven
/// patterns. Otherwise uses a 64 KiB adjacent-pair table only for collision-free
/// assignments, and Aho-Corasick for sets that would require checking chains.
/// The cutoff is experimental. No engine selection or allocation per record.
pub struct AdaptiveSet<'a>(Engine<'a>);

enum Engine<'a> {
    Packed(aho_corasick::packed::Searcher),
    Pairs(PairSet<'a>),
    Automaton(aho_corasick::AhoCorasick),
}

impl<'a> AdaptiveSet<'a> {
    pub fn new(patterns: &[&'a [u8]]) -> Option<Self> {
        if !supported(patterns) {
            return None;
        }
        if patterns.len() <= 11 {
            if let Some(searcher) = aho_corasick::packed::Searcher::new(patterns) {
                return Some(Self(Engine::Packed(searcher)));
            }
        }
        let index = PairSet::new(patterns)?;
        if index.entries.iter().any(|e| e.next != 0) {
            Some(Self(Engine::Automaton(
                aho_corasick::AhoCorasick::new(patterns).ok()?,
            )))
        } else {
            Some(Self(Engine::Pairs(index)))
        }
    }
    /// True if any pattern occurs anywhere in this byte slice.
    #[inline]
    pub fn is_match(&self, bytes: &[u8]) -> bool {
        match &self.0 {
            Engine::Packed(p) => p.find(bytes).is_some(),
            Engine::Pairs(p) => p.is_match(bytes),
            Engine::Automaton(p) => p.is_match(bytes),
        }
    }
}

impl<'a> PairSet<'a> {
    pub fn new(patterns: &[&'a [u8]]) -> Option<Self> {
        if !supported(patterns) {
            return None;
        }
        let mut heads = vec![0u8; 65536].into_boxed_slice();
        let mut entries = Vec::with_capacity(patterns.len());
        let first = patterns[0][0];
        let common_first = patterns.iter().all(|p| p[0] == first).then_some(first);
        // Favor an unused adjacent pair. A small English-frequency heuristic
        // only affects candidate counts, never which records are accepted.
        let cost = |b: u8| match b.to_ascii_lowercase() {
            b'e' | b't' | b'a' | b'i' | b'n' | b'o' | b' ' | b'r' | b's' => 4,
            b'q' | b'z' | b'x' | b'j' => 1,
            _ => 2,
        };
        let mut shortest = usize::MAX;
        for &pattern in patterns {
            shortest = shortest.min(pattern.len());
            let offset = (0..pattern.len() - 1).min_by_key(|&i| {
                let (a, b) = (pattern[i], pattern[i + 1]);
                (
                    heads[key(a, b)] != 0,
                    cost(a) + cost(b),
                    std::cmp::Reverse(i),
                )
            })?;
            let slot = &mut heads[key(pattern[offset], pattern[offset + 1])];
            entries.push(Entry {
                pattern,
                offset,
                next: *slot,
            });
            *slot = entries.len() as u8;
        }
        Some(Self {
            heads,
            entries,
            common_first,
            shortest,
        })
    }

    #[inline]
    fn verify(&self, bytes: &[u8], anchor: usize, mut id: u8) -> bool {
        while id != 0 {
            let e = &self.entries[usize::from(id) - 1];
            if let Some(start) = anchor.checked_sub(e.offset) {
                if bytes[start..].starts_with(e.pattern) {
                    return true;
                }
            }
            id = e.next;
        }
        false
    }

    /// Return true as soon as any full pattern matches. Dense collisions can
    /// make this slower than an automaton. Do not use it to report offsets.
    pub fn is_match(&self, bytes: &[u8]) -> bool {
        if bytes.len() < self.shortest {
            return false;
        }
        let mut i = 0;
        if let Some(b) = self.common_first {
            // No match can start earlier. For a missing delimiter, finish
            // without probing the pair table.
            let Some(pos) = memchr::memchr(b, bytes) else {
                return false;
            };
            i = pos;
        }
        let lookup = |a, b| self.heads[key(a, b)];
        while let Some(w) = bytes[i..].first_chunk::<5>() {
            let [a, b, c, d, e] = *w;
            let (h0, h1, h2, h3) = (lookup(a, b), lookup(b, c), lookup(c, d), lookup(d, e));
            if h0 | h1 | h2 | h3 != 0
                && (self.verify(bytes, i, h0)
                    || self.verify(bytes, i + 1, h1)
                    || self.verify(bytes, i + 2, h2)
                    || self.verify(bytes, i + 3, h3))
            {
                return true;
            }
            i += 4;
        }
        bytes[i..]
            .windows(2)
            .enumerate()
            .any(|(j, p)| self.verify(bytes, i + j, lookup(p[0], p[1])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adaptive_boundaries() {
        assert!(AdaptiveSet::new(&[]).is_none());
        assert!(AdaptiveSet::new(&[b"z"]).is_none());
        assert!(AdaptiveSet::new(&[&[9; 129]]).is_none());
        assert!(AdaptiveSet::new(&[&b"zz"[..]; 256]).is_none());
        let patterns: &[&[u8]] = &[b"aba", b"aab", b"aba", b"\xff\0", b"ab", b"bba"];
        for n in 1..=patterns.len() {
            let q = &patterns[..n];
            let a = AdaptiveSet::new(q).unwrap();
            assert_eq!(
                matches!(&a.0, Engine::Packed(_)),
                n <= 11 && aho_corasick::packed::Searcher::new(q).is_some()
            );
            for len in 0..=96 {
                for p in [b"aba".as_slice(), b"bba", b"\xff\0", b"qq"] {
                    let mut row = vec![0xfe; len];
                    row.extend_from_slice(p);
                    let yes = q.iter().any(|p| row.windows(p.len()).any(|w| w == *p));
                    assert_eq!(a.is_match(&row), yes);
                }
            }
        }
    }
    #[test]
    fn collision_routing() {
        let chains: Vec<_> = (17..=128).map(|n| vec![b'a'; n]).collect();
        let refs: Vec<_> = chains.iter().map(Vec::as_slice).collect();
        let a = AdaptiveSet::new(&refs).unwrap();
        assert!(matches!(&a.0, Engine::Automaton(_)));
        let mut row = b"aaaaaaaaaaaaaaaa!".repeat(1024);
        assert!(!a.is_match(&row));
        row.extend_from_slice(&chains[0]);
        assert!(a.is_match(&row));
        let repeated = AdaptiveSet::new(&[&b"zz"[..]; 255]).unwrap();
        assert!(repeated.is_match(b"azz"));
        assert!(!repeated.is_match(b"zaz"));
        let binary: Vec<_> = (0..255).map(|i| [i as u8, 0]).collect();
        let patterns: Vec<_> = binary.iter().map(|p| p.as_slice()).collect();
        for n in [8, 9, 10, 11, 12, 16, 255] {
            let a = AdaptiveSet::new(&patterns[..n]).unwrap();
            if n > 11 {
                assert!(matches!(a.0, Engine::Pairs(_)))
            }
            for b in 0u8..=255 {
                assert_eq!(a.is_match(&[b, 0]), (b as usize) < n);
            }
        }
    }

    #[test]
    fn boundaries() {
        assert!(PairSet::new(&[]).is_none());
        for n in [0, 1, 129] {
            assert!(PairSet::new(&[&vec![0; n]]).is_none());
        }
        assert!(PairSet::new(&[&b"ab"[..]; 256]).is_none());
        let mut needles = vec![&b"ab"[..]; 255];
        needles[0] = b"ababa";
        let set = PairSet::new(&needles).unwrap();
        assert!(set.is_match(b"zababa"));
        assert!(!set.is_match(b"a"));
        let long = [255; 128];
        let boundary = PairSet::new(&[&long]).unwrap();
        assert!(boundary.is_match(&long));
        assert!(!boundary.is_match(&long[..127]));
        let collisions: Vec<_> = (2..=128).map(|n| vec![0; n]).collect();
        let c = PairSet::new(&collisions.iter().map(Vec::as_slice).collect::<Vec<_>>()).unwrap();
        assert!(c.is_match(&[255, 0, 0]));
        assert!(!c.is_match(&[0, 1, 0]));
    }

    #[test]
    fn differential() {
        let bits = |x: usize| {
            (0..x.ilog2())
                .map(|i| if x & (1 << i) == 0 { 0 } else { 255 })
                .collect::<Vec<u8>>()
        };
        let rows: Vec<_> = (1..2048).map(bits).collect();
        for x in 4..128 {
            let a = bits(x);
            let b = bits(x ^ 1);
            let c = bits(x * 2 + 1);
            for needles in [vec![a.as_slice()], vec![a.as_slice(), &b, &c]] {
                let set = PairSet::new(&needles).unwrap();
                for row in &rows {
                    assert_eq!(
                        set.is_match(row),
                        needles
                            .iter()
                            .any(|p| row.windows(p.len()).any(|w| w == *p))
                    );
                }
            }
        }
    }
}
