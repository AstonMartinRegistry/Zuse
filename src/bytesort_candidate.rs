//! Adaptive ascending ordering of bytes. Equal keys have no associated payload.
#![forbid(unsafe_code)]

/// Append one sorted copy of `row`, preserving the existing output prefix.
/// Reuse the destination across rows. Scratch is bounded independently of length.
pub fn append_sorted_bytes(row: &[u8], out: &mut Vec<u8>) {
    let start = out.len();
    if row.len() < 24 {
        out.extend_from_slice(row);
        out[start..].sort_unstable();
        return;
    }
    // Only try compression if the first four keys agree. Every run is
    // verified before the destination changes. Unaligned final runs are valid.
    if row.len() <= 1024 && row[..4] == [row[0]; 4] && runs(row, out) {
        return;
    }
    if row.len() <= 256 {
        let n = row.len().min(255);
        scatter(&row[..n], out);
        if n < row.len() {
            let x = row[n];
            let at = out[start..].partition_point(|&v| v < x);
            out.insert(start + at, x);
        }
        return;
    }
    // Include equal neighbors in both order tests. A prefix alone is never proof.
    if row[0] <= row[row.len() - 1] {
        if row[..16].is_sorted() && ordered::<false>(&row[15..]) {
            out.extend_from_slice(row);
            return;
        }
    } else if row[..16].is_sorted_by(|a, b| a >= b) && ordered::<true>(&row[15..]) {
        out.extend_from_slice(row);
        out[start..].reverse();
        return;
    }
    out.reserve(row.len());
    if row.len() <= 65535 {
        let mut counts = [[0u16; 256]; 4];
        let (groups, tail) = row.as_chunks::<4>();
        for &[a, b, c, d] in groups {
            counts[0][a as usize] += 1;
            counts[1][b as usize] += 1;
            counts[2][c as usize] += 1;
            counts[3][d as usize] += 1;
        }
        for &v in tail {
            counts[0][v as usize] += 1;
        }
        let [mut total, b, c, d] = counts;
        for i in 0..256 {
            total[i] += b[i] + c[i] + d[i];
        }
        out.resize(start + row.len(), 0);
        let mut dst = &mut out[start..];
        for (i, &n) in total.iter().enumerate() {
            let n = usize::from(n);
            // Temporary overfill stays within the destination. Subsequent
            // buckets replace all surplus bytes before this function returns.
            if dst.len() >= 32 && n <= 32 {
                dst[..32].copy_from_slice(&[i as u8; 32]);
            } else {
                dst[..n].fill(i as u8);
            }
            dst = &mut dst[n..];
        }
    } else {
        let mut counts = [0usize; 256];
        for &v in row {
            counts[v as usize] += 1;
        }
        for (i, n) in counts.into_iter().enumerate() {
            if n > 0 {
                out.resize(out.len() + n, i as u8);
            }
        }
    }
}

fn ordered<const DESC: bool>(row: &[u8]) -> bool {
    row[..row.len() - 1]
        .iter()
        .zip(&row[1..])
        .fold(true, |ok, (a, b)| ok & if DESC { a >= b } else { a <= b })
}

// Pack value and length for up to sixteen variable-length runs. Comparing
// packed words breaks ties by length, which cannot change the byte output.
fn runs(mut row: &[u8], out: &mut Vec<u8>) -> bool {
    let len = row.len();
    let mut runs = [0u32; 16];
    let mut used = 0;
    while !row.is_empty() {
        if used == runs.len() {
            return false;
        }
        let x = row[0];
        let all = u64::from_le_bytes([x; 8]);
        let mut n = 0;
        while let Some(group) = row[n..].first_chunk::<8>() {
            let diff = u64::from_le_bytes(*group) ^ all;
            if diff != 0 {
                n += diff.trailing_zeros() as usize / 8;
                break;
            }
            n += 8;
        }
        while n < row.len() && row[n] == x {
            n += 1
        }
        runs[used] = ((x as u32) << 16) | n as u32;
        used += 1;
        row = &row[n..];
    }
    runs[..used].sort_unstable();
    out.reserve(len);
    for &run in &runs[..used] {
        out.resize(out.len() + usize::from(run as u16), (run >> 16) as u8);
    }
    true
}

// Multiplication by 0x0101... computes eight inclusive prefix sums in parallel.
// The entire row fits in one byte of count, so carries between lanes are impossible.
fn scatter(row: &[u8], out: &mut Vec<u8>) {
    let mut ends = [0u8; 256];
    for &v in row {
        ends[v as usize] += 1;
    }
    const ONES: u64 = 0x0101_0101_0101_0101;
    let mut carry = 0u64;
    for block in ends.as_chunks_mut::<8>().0 {
        let sums = u64::from_le_bytes(*block).wrapping_mul(ONES) + carry * ONES;
        *block = sums.to_le_bytes();
        carry = sums >> 56;
    }
    let n = out.len();
    out.resize(n + row.len(), 0);
    let dst = &mut out[n..];
    for &v in row {
        let end = &mut ends[v as usize];
        *end -= 1;
        dst[*end as usize] = v;
    }
}

#[cfg(test)]
mod tests {
    use super::append_sorted_bytes;
    fn check(input: &[u8]) {
        let mut dst = vec![77, 11];
        let mut want = input.to_vec();
        want.sort_unstable();
        append_sorted_bytes(input, &mut dst);
        assert_eq!(&dst[..2], &[77, 11]);
        assert_eq!(&dst[2..], want);
    }
    #[test]
    fn distributions() {
        let mut x = 478879421u64;
        for n in (0..=520).chain([4095, 4096, 4097, 65534, 65535, 65536, 65537, 131071]) {
            let mut row: Vec<_> = (0..n)
                .map(|_| {
                    x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                    (x >> 48) as u8
                })
                .collect();
            check(&row);
            check(&vec![255; n]);
            check(
                &(0..n)
                    .map(|i| if i % 2 == 0 { 0 } else { 255 })
                    .collect::<Vec<_>>(),
            );
            row.sort_unstable();
            check(&row);
            row.reverse();
            check(&row);
            for chunk in row.chunks_mut(16) {
                let t = chunk[0];
                chunk.fill(t);
            }
            check(&row);
            if n > 0 {
                row[n - 1] ^= 255;
                check(&row);
            }
        }
    }
    #[test]
    fn every_byte_and_lane() {
        for i in 0..=255u8 {
            let mut row = vec![i; 255];
            row[0] = i.wrapping_sub(1);
            row[254] = i.wrapping_add(1);
            check(&row);
        }
    }
}
