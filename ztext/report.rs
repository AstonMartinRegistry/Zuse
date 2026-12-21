#![forbid(unsafe_code)]
// Each decimal fits u32. Each row gets space for two separators and two max widths.
// Copy leading decimal groups left-aligned, then overwrite spare digits with the
// next group or separator. Each write is checked and touches initialized memory.
const fn digits(n: usize) -> [u8; 4] {
    [
        b'0' + (n / 1000) as u8,
        b'0' + (n / 100 % 10) as u8,
        b'0' + (n / 10 % 10) as u8,
        b'0' + (n % 10) as u8,
    ]
}
static QUAD: [[u8; 4]; 10000] = {
    let mut t = [[0; 4]; 10000];
    let mut i = 0;
    while i < t.len() {
        t[i] = digits(i);
        i += 1;
    }
    t
};
#[inline(always)]
fn field(dst: &mut [u8], n: u32, sep: u8) -> usize {
    let (head, groups) = if n >= 100_000_000 {
        (n / 100_000_000, 2)
    } else if n >= 10_000 {
        (n / 10_000, 1)
    } else {
        (n, 0)
    };
    let skip = usize::from(head < 1000) + usize::from(head < 100) + usize::from(head < 10);
    let mut i = 4 - skip;
    let packed = u32::from_le_bytes(QUAD[head as usize]) >> (skip * 8);
    dst[..4].copy_from_slice(&packed.to_le_bytes());
    if groups == 2 {
        dst[i..i + 4].copy_from_slice(&QUAD[(n / 10_000 % 10_000) as usize]);
        i += 4;
    }
    if groups > 0 {
        dst[i..i + 4].copy_from_slice(&QUAD[(n % 10_000) as usize]);
        i += 4;
    }
    dst[i] = sep;
    i + 1
}
pub fn report(rows: &[(u32, u32)]) -> Vec<u8> {
    let mut out = vec![0; rows.len().checked_mul(22).expect("report too large")];
    let mut offset = 0;
    for &(id, ns) in rows {
        let dst = &mut out[offset..offset + 22];
        let a = field(&mut dst[..11], id, b',');
        let b = field(&mut dst[a..], ns, b'\n');
        offset += a + b;
    }
    out.truncate(offset);
    out
}
