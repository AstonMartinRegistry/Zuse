//! Boolean validation of independent, complete UTF-8 fields. No offsets, streaming,
//! string conversions or reads outside the supplied slice.
#![forbid(unsafe_code)]

#[inline(always)]
fn word(bytes: &[u8]) -> u64 {
    u64::from_ne_bytes(bytes[..8].try_into().unwrap())
}

/// Validate independent fields with a short ASCII fast path. Two 8-byte loads
/// cover 8–16 bytes. Two additional loads cover the middle for 17–32 bytes.
/// Overlap is harmless because only the OR of the high bits is tested.
#[inline]
#[must_use]
pub fn verify_field(input: &[u8]) -> bool {
    let n = input.len();
    if (8..=32).contains(&n) {
        let mut high = word(input) | word(&input[n - 8..]);
        if n > 16 {
            high |= word(&input[8..]) | word(&input[n - 16..]);
        }
        if high & 0x8080_8080_8080_8080 == 0 {
            return true;
        }
    }
    guarded(input)
}

/// Also timed independently to measure the value of just the ASCII fast path.
/// Validate the complete slice so a code point can cross any load boundary.
#[inline(never)]
pub(super) fn guarded(input: &[u8]) -> bool {
    if input.len() < 64 {
        return smoothutf8::verify(input);
    }
    // No continuation, overlong 2-byte lead or out-of-range lead can start a
    // field. A lead byte at the end always lacks a continuation.
    !matches!(input[0], 0x80..=0xc1 | 0xf5..=0xff)
        && input[input.len() - 1] < 0xc0
        && simdutf8::compat::from_utf8(input).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(b: &[u8]) {
        let valid = std::str::from_utf8(b).is_ok();
        assert_eq!(verify_field(b), valid, "{b:?}");
        assert_eq!(guarded(b), valid, "{b:?}");
    }
    #[test]
    fn all_short() {
        check(&[]);
        for n in 0..=255 {
            check(&[n])
        }
        for pair in 0..=u16::MAX {
            check(&pair.to_be_bytes())
        }
    }
    #[test]
    fn every_scalar() {
        let mut tmp = [0; 4];
        let mut short = [b'.'; 32];
        for ch in (0..=0x10ffff).filter_map(char::from_u32) {
            let bytes = ch.encode_utf8(&mut tmp).as_bytes();
            let pos = (ch as usize % 22) + 7;
            short[pos..pos + bytes.len()].copy_from_slice(bytes);
            check(&short[..pos + bytes.len()]);
            short[pos..pos + bytes.len()].fill(b'.');
        }
    }

    #[test]
    fn endpoints() {
        for n in [7, 8, 16, 17, 31, 32, 33, 63, 64, 65, 256] {
            let mut bytes = vec![b'-'; n];
            for b in 0..=255 {
                for pos in [0, n - 1] {
                    bytes[pos] = b;
                    check(&bytes);
                    bytes[pos] = b'-';
                }
            }
            for ch in ["é", "日", "🌐", "\u{10ffff}"] {
                bytes[..ch.len()].copy_from_slice(ch.as_bytes());
                bytes[n - ch.len()..].copy_from_slice(ch.as_bytes());
                check(&bytes);
                bytes.fill(b'-');
            }
        }
    }

    #[test]
    fn transitions() {
        for n in 1..=132 {
            for align in 0..8 {
                let mut v = vec![b'x'; n + align];
                for i in align..v.len() {
                    v[i] = 0xff;
                    check(&v[align..]);
                    v[i] = b'x';
                }
            }
            for t in ["é", "人", "🌐", "\u{10ffff}"] {
                let mut v = vec![b'_'; n];
                v.extend(t.as_bytes());
                v.extend([b'x'; 12]);
                for end in n..=v.len() {
                    check(&v[..end]);
                }
            }
        }
    }
    #[test]
    fn malformed_and_sparse() {
        let mut seed = 71u64;
        for n in [
            3, 7, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 1024, 65536,
        ] {
            let mut v = vec![b'a'; n];
            for _ in 0..500 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                v[(seed as usize) % n] = (seed >> 32) as u8;
                check(&v);
            }
            for sequence in [
                &[0xc0, 0x80][..],
                &[0xed, 0xa0, 0x80],
                &[0xf4, 0x90, 0x80, 0x80],
                &[0xe0, 0x80, 0x80],
            ] {
                let mut buf = vec![b'a'; n];
                buf.extend_from_slice(sequence);
                buf.extend([b'a'; 100]);
                check(&buf);
            }
        }
    }
}
