//! Decimal u32 records for an existing String. Includes the LF delimiter.
#![forbid(unsafe_code)]
const fn make_blocks() -> [u8; 4000] {
    let mut table = [b'\n'; 4000];
    let mut i = 0usize;
    while i < 1000 {
        table[i * 4] = b'0' + (i / 100) as u8;
        table[i * 4 + 1] = b'0' + (i / 10 % 10) as u8;
        table[i * 4 + 2] = b'0' + (i % 10) as u8;
        i += 1;
    }
    table
}
// Each row contains three digits and LF. Return constant-size slices to
// specialize the copy and avoid a variable-length memcpy for short strings.
const BLOCKS: &str = match std::str::from_utf8(&make_blocks()) {
    Ok(s) => s,
    Err(_) => panic!("invalid decimal table"),
};

#[inline(always)]
fn digits(out: &mut String, x: u32) {
    let pos = x as usize * 4;
    if x < 10 {
        out.push((b'0' + x as u8) as char);
    } else if x < 100 {
        out.push_str(&BLOCKS[pos + 1..pos + 3]);
    } else {
        out.push_str(&BLOCKS[pos..pos + 3]);
    }
}

/// Append unsigned decimal u32 records, each followed by one LF.
pub fn append_u32_lines(out: &mut String, values: &[u32]) {
    for &x in values {
        let tail = (x % 1000) as usize * 4;
        match x {
            0..=9 => {
                out.push_str(&BLOCKS[tail + 2..tail + 4]);
                continue;
            }
            10..=99 => {
                out.push_str(&BLOCKS[tail + 1..tail + 4]);
                continue;
            }
            100..=999 => {}
            1000..=999_999 => digits(out, x / 1000),
            _ => {
                let head = x / 1_000_000;
                if head < 1000 {
                    digits(out, head);
                } else {
                    out.push((b'0' + (head / 1000) as u8) as char);
                    let i = (head % 1000) as usize * 4;
                    out.push_str(&BLOCKS[i..i + 3]);
                }
                let mid = (x / 1000 % 1000) as usize * 4;
                out.push_str(&BLOCKS[mid..mid + 3]);
            }
        }
        out.push_str(&BLOCKS[tail..tail + 4]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries_and_random() {
        let mut values = vec![0, u32::MAX, 1_000_000_001, 4_000_000_000];
        for i in 0..=9 {
            let x = 10u32.pow(i);
            values.extend([x - 1, x, x + 1]);
        }
        values.extend(0..100_000);
        values.extend((0..100_000u32).map(|x| x.wrapping_mul(0x9e3779b9)));
        let mut got = String::from("雪");
        append_u32_lines(&mut got, &[]);
        for chunk in values.chunks(257) {
            append_u32_lines(&mut got, chunk)
        }
        let expected = values.iter().fold(String::from("雪"), |mut s, x| {
            use std::fmt::Write;
            writeln!(s, "{x}").unwrap();
            s
        });
        assert_eq!(got, expected);
    }
}
