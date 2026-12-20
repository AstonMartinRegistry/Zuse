//! EAT candidate codec (zhuff). EDITABLE. The frozen bench and tests use only
//! `encode` and `decode` below. Any self-contained byte format is allowed, as
//! long as `decode(&encode(d), out)` gives `d` exactly for every input and
//! `decode` is memory-safe (and panic-free) on any bytes and any `out` length.
//!
//! Format v2: [256 code lengths][n: u64 LE][s: u8 streams][mode: u8]
//! [s x len: u64 LE][stream 0]..[stream s-1]. Stream i holds symbols
//! [i*n/s, (i+1)*n/s), all coded with the same canonical code (codes <= 11
//! bits). `mode` names the decode table the encoder chose for this block:
//! 0 = one symbol per entry (u16), 1 = up to two (u32, Rattle's pairs),
//! 2 = up to six symbols per entry (u64). The decoder interleaves all streams.
use crate::{
    build_multi, build_single, decode_degenerate, encode_with_lengths, fast1, histogram, limited_lengths, pair_entries, room,
    shape, tail, Baseline, Bits, ByLength, Counts, Error, Kernel, Kind, Multi, DEFAULT_LIMIT,
};

pub const MAX_STREAMS: usize = 8;
const B: u32 = 11;
const HDR0: usize = 256 + 8 + 2;

#[inline]
fn start(i: usize, n: usize, s: usize) -> usize {
    ((i as u128 * n as u128) / s as u128) as usize
}

/// Encoder policy: streams and table mode for a block.
fn policy(n: usize, lengths: &[u8; 256]) -> (usize, u8) {
    let (kind, counts) = match shape(lengths, B) {
        Ok(x) => x,
        Err(_) => return (1, 0),
    };
    let pf = pair_entries(kind, &counts, B) as f64 / (1u64 << B) as f64;
    // Measured (dev sweep, LEARNINGS.md): low pair fraction -> 4 streams of
    // the u16 single table; high -> the 6-symbol table pays for its build
    // only on larger blocks; small blocks use 2 streams of Rattle pairs.
    if pf < 0.25 {
        (4, 0)
    } else if n >= 32 << 10 {
        (4, 2)
    } else {
        (2, 1)
    }
}

/// Encodes `data` into the candidate's self-contained format.
pub fn encode(data: &[u8]) -> Vec<u8> {
    let lengths = limited_lengths(&histogram(data), DEFAULT_LIMIT);
    let (s, mode) = policy(data.len(), &lengths);
    encode_raw(data, &lengths, s, mode)
}

/// Dev hook: setting "s<streams>m<mode>".
pub fn encode_with(data: &[u8], setting: &str) -> Vec<u8> {
    let lengths = limited_lengths(&histogram(data), DEFAULT_LIMIT);
    let (s, m) = setting[1..].split_once('m').unwrap();
    encode_raw(data, &lengths, s.parse().unwrap(), m.parse().unwrap())
}

fn encode_raw(data: &[u8], lengths: &[u8; 256], s: usize, mode: u8) -> Vec<u8> {
    let n = data.len();
    let parts: Vec<Vec<u8>> = (0..s)
        .map(|i| encode_with_lengths(&data[start(i, n, s)..start(i + 1, n, s)], lengths).expect("lengths cover data"))
        .collect();
    let mut v = Vec::with_capacity(HDR0 + 8 * s + parts.iter().map(|p| p.len()).sum::<usize>());
    v.extend_from_slice(lengths);
    v.extend_from_slice(&(n as u64).to_le_bytes());
    v.push(s as u8);
    v.push(mode);
    for p in &parts {
        v.extend_from_slice(&(p.len() as u64).to_le_bytes());
    }
    for p in &parts {
        v.extend_from_slice(p);
    }
    v
}

/// Decodes exactly `out.len()` symbols; `out.len()` must equal the encoded
/// symbol count, else an error.
pub fn decode(bytes: &[u8], out: &mut [u8]) -> Result<(), Error> {
    if bytes.len() < HDR0 {
        return Err(Error::Truncated);
    }
    let mut lengths = [0u8; 256];
    lengths.copy_from_slice(&bytes[..256]);
    let n = u64::from_le_bytes(bytes[256..264].try_into().unwrap());
    let (s, mode) = (bytes[264] as usize, bytes[265]);
    if n != out.len() as u64 || s == 0 || s > MAX_STREAMS || mode > 2 {
        return Err(Error::Invalid);
    }
    let hdr = HDR0 + 8 * s;
    if bytes.len() < hdr {
        return Err(Error::Truncated);
    }
    let mut lens = [0usize; MAX_STREAMS];
    let mut total: u64 = 0;
    for i in 0..s {
        let l = u64::from_le_bytes(bytes[HDR0 + 8 * i..HDR0 + 8 + 8 * i].try_into().unwrap());
        total = total.saturating_add(l);
        lens[i] = l.min(usize::MAX as u64) as usize;
    }
    if total > (bytes.len() - hdr) as u64 {
        return Err(Error::Invalid);
    }
    let body = &bytes[hdr..];
    // A complete eight-bit canonical book assigns every symbol its own
    // value, packed least-significant bit first. Each stream thus needs
    // exactly one byte per requested output, independent of the table mode.
    if lengths == [8; 256] {
        let mut off = 0;
        for (i, &len) in lens[..s].iter().enumerate() {
            let dst = &mut out[start(i, n as usize, s)..start(i+1, n as usize, s)];
            if len < dst.len() { return Err(Error::Truncated); }
            let src = &body[off..off + dst.len()];
            for (to, &from) in dst.iter_mut().zip(src) {
                *to = from.reverse_bits();
            }
            off += len;
        }
        return Ok(());
    }
    let (kind, counts) = shape(&lengths, B)?;
    if kind != Kind::Complete {
        let mut off = 0;
        for i in 0..s {
            let (a, b) = (start(i, out.len(), s), start(i + 1, out.len(), s));
            decode_degenerate(kind, &body[off..off + lens[i]], &mut out[a..b])?;
            off += lens[i];
        }
        return Ok(());
    }
    match mode {
        0 => dispatch(&Baseline::<B> { table: build_single(&lengths, kind, &counts, B), kind }, s, body, &lens, out),
        1 => dispatch(&Multi::<B> { table: build_multi(&lengths, kind, &counts, B), kind }, s, body, &lens, out),
        _ => dispatch(&M6::<B> { table: build_m6(&lengths, &counts, B) }, s, body, &lens, out),
    }
}

fn dispatch<T: Kernel>(t: &T, s: usize, body: &[u8], lens: &[usize; MAX_STREAMS], out: &mut [u8]) -> Result<(), Error> {
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("bmi2") {
            // SAFETY: the CPU supports BMI2 (checked just above).
            return unsafe { dispatch_bmi2(t, s, body, lens, out) };
        }
    }
    dispatch_any(t, s, body, lens, out)
}

/// The same code compiled with BMI2 (shrx/bzhi: flag-free variable shifts,
/// one uop each, on the shift/lookup latency chain).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "bmi2")]
unsafe fn dispatch_bmi2<T: Kernel>(t: &T, s: usize, body: &[u8], lens: &[usize; MAX_STREAMS], out: &mut [u8]) -> Result<(), Error> {
    dispatch_any(t, s, body, lens, out)
}

#[inline(always)]
fn dispatch_any<T: Kernel>(t: &T, s: usize, body: &[u8], lens: &[usize; MAX_STREAMS], out: &mut [u8]) -> Result<(), Error> {
    match s {
        1 => decode_n::<T, 1>(t, body, lens, out),
        2 => decode_n::<T, 2>(t, body, lens, out),
        3 => decode_n::<T, 3>(t, body, lens, out),
        4 => decode_n::<T, 4>(t, body, lens, out),
        5 => decode_n::<T, 5>(t, body, lens, out),
        6 => decode_n::<T, 6>(t, body, lens, out),
        7 => decode_n::<T, 7>(t, body, lens, out),
        _ => decode_n::<T, 8>(t, body, lens, out),
    }
}

/// Up to six symbols per entry (complete codes only; the degenerate codes
/// never reach a kernel). Entry layout (u64):
/// * byte 0: total bits consumed (<= B), low so the shift can use the raw entry;
/// * bytes 1..7: the symbols, first in byte 1 (stored as one 8-byte write);
/// * byte 7: count (bits 0..3, 1..=6) | first symbol's length << 3.
pub struct M6<const B: u32> {
    table: Box<[u64]>,
}

const M6_MAX: u64 = 6;

impl<const B: u32> Kernel for M6<B> {
    const B: u32 = B;
    const W: usize = 8;
    #[inline(always)]
    fn kind(&self) -> Kind {
        Kind::Complete
    }
    #[inline(always)]
    fn lookup(&self, word: u64) -> u64 {
        let i = (word & <Self as Kernel>::MASK) as usize;
        debug_assert!(i < self.table.len());
        // SAFETY: i <= MASK = 2^B - 1 and table.len() == 2^B (built only by
        // build_m6 with `bits` = B).
        unsafe { *self.table.get_unchecked(i) }
    }
    #[inline(always)]
    unsafe fn emit(e: u64, op: *mut u8, pos: usize) -> usize {
        // SAFETY: the caller guarantees pos + 8 <= the buffer's length.
        unsafe { (op.add(pos) as *mut u64).write_unaligned((e >> 8).to_le()) };
        pos + ((e >> 56) & 7) as usize
    }
    #[inline(always)]
    fn tail_step(&self, bits: &mut Bits, out: &mut [u8], pos: usize) -> Result<usize, Error> {
        let e = self.table[(bits.word & <Self as Kernel>::MASK) as usize];
        let l1 = e >> 59;
        if l1 > bits.count {
            return Err(Error::Truncated);
        }
        out[pos] = (e >> 8) as u8;
        bits.skip(l1);
        Ok(pos + 1)
    }
}

#[derive(Clone, Copy)]
struct Seq {
    prefix: u32,
    syms: u64,
    count: u8,
    l1: u8,
}

/// Builds the M6 table level by level (Rattle's fill/widen, generalised from
/// pairs to sequences): at level w the table has 2^w entries; widening
/// copies it into the upper half, then every code sequence whose total length
/// is exactly w (at most M6_MAX codes) is stored at its own w-bit prefix.
/// Code parses are unique (prefix code), so the sequence ending exactly at w
/// is the longest one for that prefix; indexes with no such sequence keep the
/// entry copied from level w-1. Sequences of total w are made from those of
/// total w-l by appending one code of length l in the higher bits.
fn build_m6(lengths: &[u8; 256], counts: &Counts, bits: u32) -> Box<[u64]> {
    let by_len = ByLength::new(lengths, counts);
    let mut seqs: Vec<Seq> = Vec::with_capacity(1 << bits);
    let mut level = [0usize; crate::MAX_LIMIT as usize + 2];
    let mut t = vec![0u64; 1 << bits];
    let mut size = 1usize;
    for w in 1..=bits as usize {
        t.copy_within(0..size, size);
        size *= 2;
        // The last level has no descendants. Store its completed parses
        // directly, avoiding the sequence log and a second pass over it.
        if w == bits as usize {
            for &(s, c) in by_len.of(bits) {
                t[c as usize] = bits as u64 | (s as u64) << 8 | (1 | (bits as u64) << 3) << 56;
            }
            for l in 1..w {
                let symbols = by_len.of(l as u32);
                if symbols.is_empty() { continue; }
                let old = w - l;
                for q in &seqs[level[old]..level[old + 1]] {
                    if q.count as u64 >= M6_MAX { continue; }
                    let base = w as u64 | q.syms << 8
                        | ((q.count as u64 + 1) | (q.l1 as u64) << 3) << 56;
                    for &(s, c) in symbols {
                        let index = q.prefix as usize | (c as usize) << old;
                        t[index] = base | (s as u64) << (8 * (q.count as u32 + 1));
                    }
                }
            }
            break;
        }
        level[w] = seqs.len();
        for &(s, c) in by_len.of(w as u32) {
            seqs.push(Seq { prefix: c as u32, syms: s as u64, count: 1, l1: w as u8 });
        }
        for l in 1..w {
            let old = w - l;
            if counts[l] == 0 { continue; }
            for k in level[old]..level[old + 1] {
                let q = seqs[k];
                if q.count as u64 >= M6_MAX {
                    continue;
                }
                for &(s, c) in by_len.of(l as u32) {
                    seqs.push(Seq {
                        prefix: q.prefix | (c as u32) << old,
                        syms: q.syms | (s as u64) << (8 * q.count as u32),
                        count: q.count + 1,
                        l1: q.l1,
                    });
                }
            }
        }
        level[w + 1] = seqs.len();
        for k in level[w]..level[w + 1] {
            let q = seqs[k];
            t[q.prefix as usize] = w as u64 | q.syms << 8 | ((q.count as u64) | (q.l1 as u64) << 3) << 56;
        }
    }
    t.into_boxed_slice()
}

/// Interleaved decoding of N streams, then each stream finished alone.
#[inline(always)]
fn decode_n<T: Kernel, const N: usize>(t: &T, body: &[u8], lens: &[usize; MAX_STREAMS], out: &mut [u8]) -> Result<(), Error> {
    let n = out.len();
    let mut off = 0;
    let ins: [&[u8]; N] = std::array::from_fn(|i| {
        let r = &body[off..off + lens[i]];
        off += lens[i];
        r
    });
    let mut rest = out;
    let mut outs: [&mut [u8]; N] = std::array::from_fn(|i| {
        let len = start(i + 1, n, N) - start(i, n, N);
        let (a, r) = std::mem::take(&mut rest).split_at_mut(len);
        rest = r;
        a
    });
    let mut bs = [Bits::new(); N];
    let mut ps = [0usize; N];
    let ns: [usize; N] = std::array::from_fn(|i| outs[i].len());
    if (0..N).all(|i| room::<T>(ins[i], &bs[i], ps[i], ns[i])) {
        let ops: [*mut u8; N] = std::array::from_fn(|i| outs[i].as_mut_ptr());
        let mut es = [0u64; N];
        for i in 0..N {
            bs[i] = bs[i].refill(ins[i]);
            es[i] = t.lookup(bs[i].word);
        }
        loop {
            for _ in 0..T::K {
                for i in 0..N {
                    debug_assert!(ps[i] + T::W <= ns[i]);
                    // SAFETY: room() held for every stream at the top of this
                    // iteration (ps[i] + K*W <= ns[i]) and each emit advances
                    // ps[i] by at most W; ops[i] points to outs[i] of len ns[i].
                    ps[i] = unsafe { T::emit(es[i], ops[i], ps[i]) };
                    bs[i].skip_entry(es[i]);
                    es[i] = t.lookup(bs[i].word);
                }
            }
            if !(0..N).all(|i| room::<T>(ins[i], &bs[i], ps[i], ns[i])) {
                break;
            }
            for i in 0..N {
                bs[i] = bs[i].refill(ins[i]);
            }
        }
    }
    for i in 0..N {
        let o = &mut *outs[i];
        let (b, p) = fast1(t, ins[i], o, bs[i], ps[i]);
        tail(t, ins[i], o, b, p)?;
    }
    Ok(())
}
