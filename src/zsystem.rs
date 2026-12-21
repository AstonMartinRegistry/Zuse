//! Scratch storage for repeated response generation.
#[derive(Default)]
pub struct ResponseBuffer {
    bytes: Vec<u8>,
    max_retained: usize,
}
impl ResponseBuffer {
    /// Cap retained capacity between calls, without limiting a single response.
    pub fn new(max_retained: usize) -> Self {
        Self {
            bytes: Vec::new(),
            max_retained,
        }
    }
    /// Append a response into empty storage and borrow it until the next call.
    /// Oversized storage is dropped at the start of the next call. Clearing
    /// does not erase old bytes. Do not use for secrets requiring zeroization.
    pub fn write(&mut self, fill: impl FnOnce(&mut Vec<u8>)) -> &[u8] {
        if self.bytes.capacity() > self.max_retained {
            self.bytes = Vec::new()
        }
        self.bytes.clear();
        fill(&mut self.bytes);
        &self.bytes
    }
}

/// Reuse two strings across records. The limit applies to each buffer at the
/// start of the next call. It neither limits record length nor erases secrets.
///
/// ```
/// use zuse::zsystem::{RecordBuffers, increment};
/// let mut buffers = RecordBuffers::new(4096);
/// let mut counts = std::collections::HashMap::new();
/// let (line, upper) = buffers.write(|line| {
///     line.push_str("blue item");
///     zuse::itoa::push(line, 42u32);
/// });
/// assert_eq!(upper, "BLUE,ITEM42");
/// for word in line.split(' ') { increment(&mut counts, word).unwrap(); }
/// assert_eq!(counts["item42"], 1);
/// ```
pub struct RecordBuffers {
    line: String,
    upper: String,
    max_retained: usize,
}

impl RecordBuffers {
    pub fn new(max_retained: usize) -> Self {
        Self {
            line: String::new(),
            upper: String::new(),
            max_retained,
        }
    }

    /// Fill an empty line and borrow both the original and the uppercase
    /// equivalent of its space-separated fields joined with commas.
    /// Only literal ASCII spaces separate fields. Empty fields are preserved.
    #[inline]
    pub fn write(&mut self, fill: impl FnOnce(&mut String)) -> (&str, &str) {
        for s in [&mut self.line, &mut self.upper] {
            if s.capacity() > self.max_retained {
                *s = String::new();
            }
            s.clear();
        }
        fill(&mut self.line);
        if self.line.is_ascii() {
            self.upper.extend(self.line.bytes().map(|b| {
                if b == b' ' {
                    ','
                } else {
                    b.to_ascii_uppercase() as char
                }
            }));
        } else {
            for (i, field) in self.line.split(' ').enumerate() {
                if i != 0 {
                    self.upper.push(',');
                }
                self.upper.push_str(&field.to_uppercase());
            }
        }
        (&self.line, &self.upper)
    }
}

/// Increment a recurring string key without allocating on hits. Returns the
/// new count or None on overflow, leaving the previous count unchanged.
/// For mostly unseen keys, compare with the standard entry API.
#[inline]
pub fn increment<S: std::hash::BuildHasher>(
    counts: &mut std::collections::HashMap<String, u32, S>,
    key: &str,
) -> Option<u32> {
    if let Some(n) = counts.get_mut(key) {
        *n = n.checked_add(1)?;
        Some(*n)
    } else {
        counts.insert(key.to_owned(), 1);
        Some(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records_match_split_upper_join() {
        let mut buffers = RecordBuffers::new(4096);
        for a in ["", " x ", "  ", "ß", "ﬃ", "Σ", "a,b", "\0", "中文", "🦀"] {
            for b in ["", " ", "  ", "é", "\t", "\n"] {
                let input = format!("{a}{b}{a}");
                let expected = input
                    .split(' ')
                    .map(str::to_uppercase)
                    .collect::<Vec<_>>()
                    .join(",");
                assert_eq!(
                    buffers.write(|s| s.push_str(&input)),
                    (input.as_str(), expected.as_str())
                );
            }
        }
        let ascii: String = (0..=127).map(char::from).collect();
        assert_eq!(
            buffers.write(|s| s.push_str(&ascii)).1,
            ascii.to_uppercase().replace(' ', ",")
        );
    }

    #[test]
    fn bounded_retention() {
        let mut buffers = RecordBuffers::new(128);
        buffers.write(|s| s.push_str("abc"));
        buffers.write(|_| {});
        assert!(buffers.line.capacity() >= 3 && buffers.upper.capacity() >= 3);
        buffers.write(|s| s.push_str(&"x".repeat(512)));
        assert_eq!(buffers.write(|_| {}), ("", ""));
        assert_eq!((buffers.line.capacity(), buffers.upper.capacity()), (0, 0));
    }

    #[test]
    fn repeated_keys_and_overflow() {
        let mut counts = std::collections::HashMap::new();
        for key in ["", "ß", "abc"] {
            assert_eq!(increment(&mut counts, key), Some(1));
            let ptr = counts.get_key_value(key).unwrap().0.as_ptr();
            assert_eq!(increment(&mut counts, key), Some(2));
            assert_eq!(counts.get_key_value(key).unwrap().0.as_ptr(), ptr);
            counts.insert(key.into(), u32::MAX);
            assert_eq!(increment(&mut counts, key), None);
            assert_eq!(counts[key], u32::MAX);
        }
    }
}
