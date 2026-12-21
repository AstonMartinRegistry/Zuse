/// Reusable case-sensitive byte substring search with at most one insertion,
/// deletion, substitution or adjacent swap. Each UTF-8 byte counts separately.
/// No normalization or regex syntax. Use Finder for exact matching.
pub struct ByteMatcher {
    masks: [u64; 256],
    accept: u64,
    len: usize,
}
impl ByteMatcher {
    /// Accepts 2 through 64 bytes. Shorter needles have degenerate one-edit matches.
    pub fn new(needle: &[u8]) -> Option<Self> {
        if !(2..=64).contains(&needle.len()) {
            return None;
        }
        let mut masks = [0; 256];
        for (i, &b) in needle.iter().enumerate() {
            masks[b as usize] |= 1u64 << i;
        }
        Some(Self {
            masks,
            accept: 1u64 << (needle.len() - 1),
            len: needle.len(),
        })
    }
    /// Return true if any contiguous substring matches, including exact matches.
    pub fn is_match(&self, text: &[u8]) -> bool {
        if text.len() < self.len - 1 {
            return false;
        }
        let (mut exact, mut one, mut swapped) = (0u64, 1u64, 0u64);
        for &b in text {
            let mask = self.masks[b as usize];
            // Bit i represents prefix length i+1. Restart the match at every byte.
            let advance = (exact << 1) | 1;
            let next = advance & mask;
            // Match following an edit, substitute, insert, delete, or finish swap.
            one =
                (((one << 1) | 1) & mask) | advance | exact | (next << 1) | ((swapped & mask) << 1);
            if one & self.accept != 0 {
                return true;
            }
            swapped = advance & (mask >> 1);
            exact = next;
        }
        false
    }
}

/// Parse unsigned ASCII into exact minor units. Require at least one integer
/// digit and exactly SCALE fractional digits. SCALE=0 forbids a decimal point.
/// Reject overflow, signs, spaces, trailing bytes, and scientific notation.
pub fn parse_fixed<const SCALE: usize>(bytes: &[u8]) -> Option<u64> {
    let whole = if SCALE == 0 {
        bytes.len()
    } else {
        let pos = bytes.len().checked_sub(SCALE)?.checked_sub(1)?;
        if bytes[pos] != b'.' {
            return None;
        }
        pos
    };
    if whole == 0 {
        return None;
    }
    let mut value = 0u64;
    for &b in bytes[..whole].iter().chain(&bytes[bytes.len() - SCALE..]) {
        let d = b.wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        value = value.checked_mul(10)?.checked_add(u64::from(d))?;
    }
    Some(value)
}
