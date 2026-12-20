//! Reusable substring search: build once, search many haystacks. Same result as `hay.contains(needle)`.
//! std's `str::contains(&str)` builds a Two-Way searcher (critical factorization, byteset) on every call,
//! which dominates for short haystacks. This keeps a prebuilt memchr::memmem::Finder (SIMD prefilter).

pub struct Finder {
    f: memchr::memmem::Finder<'static>,
    empty: bool,
}

impl Finder {
    pub fn new(needle: &str) -> Self {
        Finder {
            f: memchr::memmem::Finder::new(needle.as_bytes()).into_owned(),
            empty: needle.is_empty(),
        }
    }
    #[inline]
    pub fn contains(&self, hay: &str) -> bool {
        self.empty || self.f.find(hay.as_bytes()).is_some()
    }
    /// Same as `hay.find(needle)`.
    #[inline]
    pub fn find(&self, hay: &str) -> Option<usize> {
        self.f.find(hay.as_bytes())
    }
}

/// Small-needle finder without external SIMD: for haystacks that are typically short (names, tags),
/// a first-byte memchr + verify loop. Same result as `hay.contains(needle)`.
pub struct ShortFinder {
    n: Box<[u8]>,
}
impl ShortFinder {
    pub fn new(needle: &str) -> Self {
        ShortFinder {
            n: needle.as_bytes().into(),
        }
    }
    #[inline]
    pub fn contains(&self, hay: &str) -> bool {
        let h = hay.as_bytes();
        let n = &self.n[..];
        if n.is_empty() {
            return true;
        }
        if h.len() < n.len() {
            return false;
        }
        let first = n[0];
        let last_start = h.len() - n.len();
        let mut i = 0;
        while i <= last_start {
            match memchr::memchr(first, &h[i..=last_start]) {
                None => return false,
                Some(p) => {
                    let s = i + p;
                    if &h[s..s + n.len()] == n {
                        return true;
                    }
                    i = s + 1;
                }
            }
        }
        false
    }
}
