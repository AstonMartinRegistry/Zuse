//! Canonical, length-limited Huffman coding over bytes, DEFLATE-style
//! LSB-first bit packing, with table decoders behind one interface:
//!
//! * [`Baseline`]: one table lookup per symbol (entry = length + symbol),
//!   64-bit branchless refill, and the next entry looked up *before* the
//!   refill (libdeflate style), so the refill is off the lookup→shift chain.
//! * [`Multi`]: the trick from Rattle's verified inflate
//!   (`examples/zlib/inflate/src/tables.rt`, `symbols.rt`): an entry holds one
//!   *or two* symbols whose total length fits the table index, and the inner
//!   loop stores both symbol bytes unconditionally and advances the output by
//!   the entry's count, with no branch on how many symbols it held.
//! * [`Auto`]: builds whichever of the two the code favours, from the
//!   fraction of table entries that hold a pair.
//!
//! Every decoder also decodes a two-stream format ([`encode_x2`]): the
//! symbols are split in two halves coded as independent bitstreams that the
//! decoder interleaves, which breaks the per-symbol latency chain in another
//! way and stacks with the pair trick.
//!
//! Code validity follows DEFLATE: a code must be complete, except that a code
//! with a single symbol of length 1 ("lone") is allowed; in it only the bit
//! `0` is a code and the bit `1` is invalid. See NOTES.md.

pub mod cand;
pub mod data;
pub mod lengths;

pub use lengths::{canonical_codes, kraft, limited_lengths, max_length, MAX_LIMIT};

/// Default maximum code length used by [`encode`].
pub const DEFAULT_LIMIT: u8 = 11;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// A length is too long for the decoder's table (or above
    /// [`MAX_LIMIT`]), or the code is over-subscribed, or it is incomplete
    /// other than a lone 1-bit code.
    BadLengths,
    /// The input ran out before `n` symbols were decoded.
    Truncated,
    /// The input holds a bit pattern that is not a code (only possible for a
    /// lone or empty code; complete codes have no invalid patterns).
    Invalid,
}

/// The shape of a valid code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// No symbols. Nothing can be decoded.
    Empty,
    /// One symbol, code `0`, length 1.
    Lone(u8),
    /// Two or more symbols, Kraft sum exactly 1.
    Complete,
}

/// Number of symbols of each length 0..=MAX_LIMIT.
type Counts = [u32; MAX_LIMIT as usize + 1];

/// DEFLATE-style validity, with all lengths at most `most` bits, in one pass
/// over the lengths; also returns the per-length counts.
fn shape(lengths: &[u8; 256], most: u32) -> Result<(Kind, Counts), Error> {
    let most = most.min(MAX_LIMIT as u32) as usize;
    // Four independent counters avoid a serialized increment chain when
    // many adjacent symbols share a length, including absent symbols.
    let mut striped = [[0u32; MAX_LIMIT as usize + 1]; 4];
    for row in lengths.chunks_exact(4) {
        for lane in 0..4 {
            let l = row[lane] as usize;
            if l > most { return Err(Error::BadLengths); }
            striped[lane][l] += 1;
        }
    }
    let counts: Counts = std::array::from_fn(|i| striped.iter().map(|lane| lane[i]).sum());
    let used = 256 - counts[0];
    let kraft: u64 = (1..=most).map(|l| (counts[l] as u64) << (MAX_LIMIT as usize - l)).sum();
    let kind = match used {
        0 => Kind::Empty,
        1 if counts[1] == 1 => {
            Kind::Lone(lengths.iter().position(|&l| l == 1).unwrap() as u8)
        }
        1 => return Err(Error::BadLengths),
        _ if kraft == 1 << MAX_LIMIT => Kind::Complete,
        _ => return Err(Error::BadLengths),
    };
    Ok((kind, counts))
}

fn validate(lengths: &[u8; 256], most: u32) -> Result<Kind, Error> {
    shape(lengths, most).map(|(k, _)| k)
}

/// An encoded block: the code lengths, the packed bits, and the symbol count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Encoded {
    pub lengths: [u8; 256],
    pub bits: Vec<u8>,
    pub n: usize,
}

/// A two-stream block: symbols `[0, first_half(n))` are in `a`, the rest in
/// `b`, both coded with `lengths`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Encoded2 {
    pub lengths: [u8; 256],
    pub a: Vec<u8>,
    pub b: Vec<u8>,
    pub n: usize,
}

/// Symbols in the first stream of a two-stream block of `n` symbols.
pub fn first_half(n: usize) -> usize {
    n - n / 2
}

/// Byte frequencies of `data`.
pub fn histogram(data: &[u8]) -> [u64; 256] {
    let mut f = [0u64; 256];
    for &b in data {
        f[b as usize] += 1;
    }
    f
}

/// Encodes `data` with an optimal code limited to `limit` bits.
pub fn encode_with_limit(data: &[u8], limit: u8) -> Encoded {
    let lengths = limited_lengths(&histogram(data), limit);
    let bits = encode_with_lengths(data, &lengths).expect("lengths cover data");
    Encoded { lengths, bits, n: data.len() }
}

/// Encodes `data` with an optimal code limited to [`DEFAULT_LIMIT`] bits.
pub fn encode(data: &[u8]) -> Encoded {
    encode_with_limit(data, DEFAULT_LIMIT)
}

/// Two-stream encoding with an optimal code limited to `limit` bits.
pub fn encode_x2_with_limit(data: &[u8], limit: u8) -> Encoded2 {
    let lengths = limited_lengths(&histogram(data), limit);
    let (x, y) = data.split_at(first_half(data.len()));
    Encoded2 {
        lengths,
        a: encode_with_lengths(x, &lengths).expect("lengths cover data"),
        b: encode_with_lengths(y, &lengths).expect("lengths cover data"),
        n: data.len(),
    }
}

/// Two-stream encoding with [`DEFAULT_LIMIT`].
pub fn encode_x2(data: &[u8]) -> Encoded2 {
    encode_x2_with_limit(data, DEFAULT_LIMIT)
}

/// Packs `data` with the canonical code of `lengths`, LSB-first. `None` if
/// the lengths are not a valid code (the same rule the decoders apply:
/// complete, or a lone length-1 code, or empty) or a byte of `data` has no
/// code.
pub fn encode_with_lengths(data: &[u8], lengths: &[u8; 256]) -> Option<Vec<u8>> {
    validate(lengths, MAX_LIMIT as u32).ok()?;
    let codes = canonical_codes(lengths)?;
    let mut out = Vec::with_capacity(data.len() / 2 + 16);
    let mut acc: u64 = 0;
    let mut n: u32 = 0;
    for &b in data {
        let l = lengths[b as usize] as u32;
        if l == 0 {
            return None;
        }
        acc |= (codes[b as usize] as u64) << n;
        n += l;
        if n >= 32 {
            out.extend_from_slice(&(acc as u32).to_le_bytes());
            acc >>= 32;
            n -= 32;
        }
    }
    while n > 0 {
        out.push(acc as u8);
        acc >>= 8;
        n = n.saturating_sub(8);
    }
    Some(out)
}

/// A decoder built once from code lengths and used for many blocks.
pub trait Decoder: Sized {
    const NAME: &'static str;
    fn new(lengths: &[u8; 256]) -> Result<Self, Error>;
    /// Decodes exactly `out.len()` symbols from `input`.
    fn decode_into(&self, input: &[u8], out: &mut [u8]) -> Result<(), Error>;
    /// Decodes a two-stream block: `out[..first_half(n)]` from `a`, the rest
    /// from `b`, interleaving the two streams. Errors of `a` are reported
    /// before errors of `b`.
    fn decode_x2_into(&self, a: &[u8], b: &[u8], out: &mut [u8]) -> Result<(), Error>;

    fn decode(&self, input: &[u8], n: usize) -> Result<Vec<u8>, Error> {
        let mut out = vec![0u8; n];
        self.decode_into(input, &mut out)?;
        Ok(out)
    }
    fn decode_x2(&self, enc: &Encoded2) -> Result<Vec<u8>, Error> {
        let mut out = vec![0u8; enc.n];
        self.decode_x2_into(&enc.a, &enc.b, &mut out)?;
        Ok(out)
    }
}

/// For every `bits`-bit index (LSB-first), the symbol and length of the code
/// it starts with. A lone code fills every index (its decoders never use the
/// table, see [`decode_degenerate`]); an empty code gives zero lengths.
/// Direct per-index construction, kept as the test oracle for the
/// level-by-level builders.
#[cfg(test)]
fn single_entries(lengths: &[u8; 256], kind: Kind, bits: u32) -> Vec<(u8, u8)> {
    let size = 1usize << bits;
    match kind {
        Kind::Empty => vec![(0, 0); size],
        Kind::Lone(s) => vec![(s, 1); size],
        Kind::Complete => {
            let codes = canonical_codes(lengths).expect("validated");
            let mut table = vec![(0u8, 0u8); size];
            for s in 0..256 {
                let l = lengths[s] as u32;
                if l == 0 {
                    continue;
                }
                let mut i = codes[s] as usize;
                while i < size {
                    table[i] = (s as u8, l as u8);
                    i += 1 << l;
                }
            }
            debug_assert!(table.iter().all(|&(_, l)| l != 0));
            table
        }
    }
}

/// Codes of a complete code sorted by (length, symbol), with their
/// bit-reversed canonical codes: `sorted[first[l]..first[l + 1]]` are the
/// symbols of length `l`. Counting sort, no allocation.
struct ByLength {
    sorted: [(u8, u16); 256],
    first: [usize; MAX_LIMIT as usize + 2],
}

impl ByLength {
    fn new(lengths: &[u8; 256], counts: &Counts) -> Self {
        let mut first = [0usize; MAX_LIMIT as usize + 2];
        for l in 1..=MAX_LIMIT as usize {
            first[l + 1] = first[l] + counts[l] as usize;
        }
        // Canonical code of the first symbol of each length (DEFLATE 3.2.2).
        let mut code = [0u32; MAX_LIMIT as usize + 1];
        let mut c = 0u32;
        for l in 1..=MAX_LIMIT as usize {
            c = (c + counts[l - 1] * (l > 1) as u32) << 1;
            code[l] = c;
        }
        let mut next = first;
        let mut sorted = [(0u8, 0u16); 256];
        for s in 0..256 {
            let l = lengths[s] as usize;
            if l != 0 {
                let k = next[l];
                next[l] += 1;
                let rev = (code[l] + (k - first[l]) as u32).reverse_bits() >> (32 - l);
                sorted[k] = (s as u8, rev as u16);
            }
        }
        ByLength { sorted, first }
    }
    #[inline(always)]
    fn of(&self, l: u32) -> &[(u8, u16)] {
        &self.sorted[self.first[l as usize]..self.first[l as usize + 1]]
    }
}

/// Builds a 2^`bits` table level by level, as Rattle's `fill`/`widen` do
/// (`inflate/src/tables.rt`, `table.rt`): at level `w` the table has 2^w
/// entries; widening copies it into its upper half (every entry written so
/// far depends on at most `w` bits), then `put(level, table)` writes the
/// entries whose total length is exactly `w + 1`. Total work: about 2^bits
/// element copies (memcpy) plus one store per entry kind.
fn build_by_levels<E: Copy + Default>(bits: u32, mut put: impl FnMut(u32, &mut [E])) -> Box<[E]> {
    let mut t = vec![E::default(); 1usize << bits];
    let mut size = 1usize;
    for w in 1..=bits {
        t.copy_within(0..size, size);
        size *= 2;
        put(w, &mut t[..size]);
    }
    t.into_boxed_slice()
}

/// Baseline table (`length | symbol << 8`) by levels.
fn build_single(lengths: &[u8; 256], kind: Kind, counts: &Counts, bits: u32) -> Box<[u16]> {
    if kind != Kind::Complete {
        return vec![0u16; 1 << bits].into_boxed_slice();
    }
    let by_len = ByLength::new(lengths, counts);
    build_by_levels(bits, |w, t: &mut [u16]| {
        for &(s, c) in by_len.of(w) {
            t[c as usize] = w as u16 | (s as u16) << 8;
        }
    })
}

/// Multi table entry for one symbol / for a pair (layout: see [`Multi`]).
#[inline(always)]
fn one(s: u8, l: u32) -> u32 {
    l | (s as u32) << 8 | l << 24 | 1 << 28
}
#[inline(always)]
fn two(s1: u8, l1: u32, s2: u8, l2: u32) -> u32 {
    (l1 + l2) | (s1 as u32) << 8 | (s2 as u32) << 16 | l1 << 24 | 2 << 28
}

/// Multi table by levels, as Rattle's `fill` does with `put_literals` and
/// `put_pairs`: at level `w`, the single codes of length `w`, then every
/// pair whose lengths `a + b == w` (first code in the low `a` bits). Pairs
/// occupy disjoint index prefixes, so at most 2^bits pair stores happen.
fn build_multi(lengths: &[u8; 256], kind: Kind, counts: &Counts, bits: u32) -> Box<[u32]> {
    if kind != Kind::Complete {
        return vec![0u32; 1 << bits].into_boxed_slice();
    }
    let by_len = ByLength::new(lengths, counts);
    build_by_levels(bits, |w, t: &mut [u32]| {
        for &(s, c) in by_len.of(w) {
            t[c as usize] = one(s, w);
        }
        for a in 1..w {
            if counts[a as usize] == 0 { continue; }
            let b = w - a;
            for &(s2, c2) in by_len.of(b) {
                let high = (c2 as usize) << a;
                for &(s1, c1) in by_len.of(a) {
                    t[high | c1 as usize] = two(s1, a, s2, b);
                }
            }
        }
    })
}

/// Number of `bits`-bit indexes that hold a pair, from the lengths alone:
/// a pair of codes of lengths a, b with a + b <= bits fills 2^(bits-a-b)
/// indexes, so the count is sum over such (a, b) of n_a * n_b * 2^(bits-a-b).
/// O(bits^2). Equals what [`Multi::pair_fraction`] counts, times 2^bits.
fn pair_entries(kind: Kind, counts: &Counts, bits: u32) -> u64 {
    if kind != Kind::Complete {
        return 0;
    }
    let n = counts.map(|c| c as u64);
    let mut total = 0;
    for a in 1..bits {
        for b in 1..=bits - a {
            total += n[a as usize] * n[b as usize] << (bits - a - b);
        }
    }
    total
}

/// Decoding for the empty and lone codes, which have invalid bit patterns:
/// the empty code has no codes, and the lone code has only `0`. Matches the
/// bit-at-a-time reference exactly (an invalid bit is reported before a
/// truncation that comes after it).
fn decode_degenerate(kind: Kind, input: &[u8], out: &mut [u8]) -> Result<(), Error> {
    let n = out.len();
    if n == 0 {
        return Ok(());
    }
    match kind {
        Kind::Complete => unreachable!(),
        Kind::Empty => Err(if input.is_empty() { Error::Truncated } else { Error::Invalid }),
        Kind::Lone(s) => {
            // Symbol k is bit k, which must be 0. Look for a 1 among the
            // first min(n, 8*len) bits.
            let avail = input.len().saturating_mul(8);
            let check = n.min(avail);
            let full = check / 8;
            if input[..full].iter().any(|&b| b != 0) {
                return Err(Error::Invalid);
            }
            let rem = check % 8;
            if rem != 0 && input[full] & ((1u8 << rem) - 1) != 0 {
                return Err(Error::Invalid);
            }
            if n > avail {
                return Err(Error::Truncated);
            }
            out.fill(s);
            Ok(())
        }
    }
}

/// LSB-first bit reader: the low `count` bits of `word` are the next input
/// bits; `next` is the first byte not yet loaded. Above `count`, `word` holds
/// further input bits or zeros (never anything else), as in Rattle's
/// `common/src/bits.rt`.
#[derive(Clone, Copy)]
struct Bits {
    word: u64,
    count: u64,
    next: usize,
}

impl Bits {
    #[inline(always)]
    fn new() -> Self {
        Bits { word: 0, count: 0, next: 0 }
    }

    /// Branchless refill to at least 56 bits (Rattle's `Bits::refill`).
    /// Caller guarantees `next + 8 <= input.len()` and `count < 64`.
    #[inline(always)]
    fn refill(self, input: &[u8]) -> Self {
        debug_assert!(self.next + 8 <= input.len());
        debug_assert!(self.count < 64);
        // SAFETY: every caller checks next + 8 <= input.len() first, so the
        // 8-byte unaligned read is inside `input` (debug_assert above).
        let v = unsafe { (input.as_ptr().add(self.next) as *const u64).read_unaligned() };
        Bits {
            word: self.word | u64::from_le(v) << self.count,
            count: self.count | 56,
            next: self.next + ((self.count ^ 63) >> 3) as usize,
        }
    }

    /// The same anywhere: near the end it loads zeros past the input and does
    /// not count them. Safe code, used only in the tail.
    #[inline(always)]
    fn fill(self, input: &[u8]) -> Self {
        if input.len() - self.next >= 8 {
            self.refill(input)
        } else {
            self.fill_last(input)
        }
    }

    #[inline(never)]
    fn fill_last(self, input: &[u8]) -> Self {
        let rest = &input[self.next..];
        let mut last = [0u8; 8];
        last[..rest.len()].copy_from_slice(rest);
        let taken = rest.len().min(((63 - self.count) / 8) as usize);
        let mask = if taken == 8 { u64::MAX } else { (1u64 << (8 * taken)) - 1 };
        Bits {
            word: self.word | (u64::from_le_bytes(last) & mask) << self.count,
            count: self.count + taken as u64 * 8,
            next: self.next + taken,
        }
    }

    /// Skips the bits named by the low byte of a table entry. The shift uses
    /// the whole entry: `wrapping_shr` masks the amount to its low 6 bits,
    /// which equal the low byte since lengths are <= 24 < 64.
    #[inline(always)]
    fn skip_entry(&mut self, e: u64) {
        debug_assert!(e & 0xff <= self.count && e & 0xc0 == 0);
        self.word = self.word.wrapping_shr(e as u32);
        self.count -= e & 0xff;
    }

    #[inline(always)]
    fn skip(&mut self, n: u64) {
        debug_assert!(n <= self.count);
        self.word >>= n;
        self.count -= n;
    }
}

/// What a fast loop needs of a table. Implemented by [`Baseline`] and
/// [`Multi`]; the loops below are shared.
trait Kernel {
    /// Table index width.
    const B: u32;
    /// Most bytes one entry writes (and advances).
    const W: usize;
    /// Entries per refill with the next entry looked up before the refill:
    /// after a refill at least 56 bits are counted; after K entries of at
    /// most B bits, at least 56 - K*B >= B remain, so the lookahead lookup
    /// reads only real bits.
    const K: usize = ((56 - Self::B) / Self::B) as usize;
    const MASK: u64 = (1 << Self::B) - 1;

    fn kind(&self) -> Kind;
    /// The entry for the low B bits of `word`, as a u64 whose low byte is the
    /// number of bits it consumes.
    fn lookup(&self, word: u64) -> u64;
    /// Stores the entry's output at `op + pos` and returns the new `pos`.
    ///
    /// # Safety
    /// `pos + W <= len` of the buffer `op` points to.
    unsafe fn emit(e: u64, op: *mut u8, pos: usize) -> usize;
    /// One checked step for the tail: decodes at least one symbol into
    /// `out[pos..]` (`pos < out.len()`) from `bits` (filled), or fails.
    fn tail_step(&self, bits: &mut Bits, out: &mut [u8], pos: usize) -> Result<usize, Error>;
}

/// Room checks for the fast loops.
#[inline(always)]
fn room<T: Kernel>(input: &[u8], bits: &Bits, pos: usize, n: usize) -> bool {
    bits.next + 8 <= input.len() && pos + T::K * T::W <= n
}

/// Single-stream fast loop: returns where it stopped.
#[inline(always)]
fn fast1<T: Kernel>(t: &T, input: &[u8], out: &mut [u8], mut bits: Bits, mut pos: usize) -> (Bits, usize) {
    let n = out.len();
    if !room::<T>(input, &bits, pos, n) {
        return (bits, pos);
    }
    let op = out.as_mut_ptr();
    bits = bits.refill(input);
    let mut e = t.lookup(bits.word);
    loop {
        for _ in 0..T::K {
            debug_assert!(pos + T::W <= n);
            // SAFETY: room() gave pos + K*W <= n at the top of this iteration,
            // and each of the K emits advances pos by at most W.
            pos = unsafe { T::emit(e, op, pos) };
            bits.skip_entry(e);
            e = t.lookup(bits.word);
        }
        if !room::<T>(input, &bits, pos, n) {
            break;
        }
        bits = bits.refill(input);
    }
    (bits, pos)
}

/// Exact, checked decoding of what remains.
#[inline(always)]
fn tail<T: Kernel>(t: &T, input: &[u8], out: &mut [u8], mut bits: Bits, mut pos: usize) -> Result<(), Error> {
    while pos < out.len() {
        bits = bits.fill(input);
        pos = t.tail_step(&mut bits, out, pos)?;
    }
    Ok(())
}

fn decode1<T: Kernel>(t: &T, input: &[u8], out: &mut [u8]) -> Result<(), Error> {
    if t.kind() != Kind::Complete {
        return decode_degenerate(t.kind(), input, out);
    }
    let (bits, pos) = fast1(t, input, out, Bits::new(), 0);
    tail(t, input, out, bits, pos)
}

fn decode2<T: Kernel>(t: &T, a: &[u8], b: &[u8], out: &mut [u8]) -> Result<(), Error> {
    let (oa, ob) = out.split_at_mut(first_half(out.len()));
    if t.kind() != Kind::Complete {
        decode_degenerate(t.kind(), a, oa)?;
        return decode_degenerate(t.kind(), b, ob);
    }
    let (mut ba, mut bb) = (Bits::new(), Bits::new());
    let (mut pa, mut pb) = (0usize, 0usize);
    let (na, nb) = (oa.len(), ob.len());
    if room::<T>(a, &ba, pa, na) && room::<T>(b, &bb, pb, nb) {
        let (opa, opb) = (oa.as_mut_ptr(), ob.as_mut_ptr());
        ba = ba.refill(a);
        bb = bb.refill(b);
        let (mut ea, mut eb) = (t.lookup(ba.word), t.lookup(bb.word));
        loop {
            for _ in 0..T::K {
                debug_assert!(pa + T::W <= na && pb + T::W <= nb);
                // SAFETY: room() held for both streams at the top of this
                // iteration (pa + K*W <= na, pb + K*W <= nb) and each emit
                // advances its pos by at most W.
                pa = unsafe { T::emit(ea, opa, pa) };
                pb = unsafe { T::emit(eb, opb, pb) };
                ba.skip_entry(ea);
                bb.skip_entry(eb);
                ea = t.lookup(ba.word);
                eb = t.lookup(bb.word);
            }
            if !(room::<T>(a, &ba, pa, na) && room::<T>(b, &bb, pb, nb)) {
                break;
            }
            ba = ba.refill(a);
            bb = bb.refill(b);
        }
    }
    // Finish each stream alone.
    let (ba, pa) = fast1(t, a, oa, ba, pa);
    tail(t, a, oa, ba, pa)?;
    let (bb, pb) = fast1(t, b, ob, bb, pb);
    tail(t, b, ob, bb, pb)
}

// ---------------------------------------------------------------------------
// Baseline: one symbol per lookup.
// ---------------------------------------------------------------------------

/// Single-symbol table decoder with a `B`-bit index (codes up to `B` bits).
/// Entry: `length | symbol << 8` in a `u16`. Length in the low byte lets the
/// shift use the raw entry (`wrapping_shr` masks to 6 bits: one `shr` on
/// x86), keeping a zero-extend off the latency chain.
pub struct Baseline<const B: u32> {
    table: Box<[u16]>,
    kind: Kind,
}

impl<const B: u32> Kernel for Baseline<B> {
    const B: u32 = B;
    const W: usize = 1;

    #[inline(always)]
    fn kind(&self) -> Kind {
        self.kind
    }
    #[inline(always)]
    fn lookup(&self, word: u64) -> u64 {
        let i = (word & <Self as Kernel>::MASK) as usize;
        debug_assert!(i < self.table.len());
        // SAFETY: i <= MASK = 2^B - 1 and table.len() == 2^B (the table is
        // private and only built by `build_single`, which makes 2^B entries).
        unsafe { *self.table.get_unchecked(i) as u64 }
    }
    #[inline(always)]
    unsafe fn emit(e: u64, op: *mut u8, pos: usize) -> usize {
        // SAFETY: the caller guarantees pos + 1 <= the buffer's length.
        unsafe { op.add(pos).write((e >> 8) as u8) };
        pos + 1
    }
    #[inline(always)]
    fn tail_step(&self, bits: &mut Bits, out: &mut [u8], pos: usize) -> Result<usize, Error> {
        let e = self.table[(bits.word & <Self as Kernel>::MASK) as usize];
        let l = (e & 0xff) as u64;
        if l > bits.count {
            return Err(Error::Truncated);
        }
        out[pos] = (e >> 8) as u8;
        bits.skip(l);
        Ok(pos + 1)
    }
}

impl<const B: u32> Decoder for Baseline<B> {
    const NAME: &'static str = "baseline";

    fn new(lengths: &[u8; 256]) -> Result<Self, Error> {
        assert!(B >= 1 && B <= MAX_LIMIT as u32);
        let (kind, counts) = shape(lengths, B)?;
        Ok(Baseline { table: build_single(lengths, kind, &counts, B), kind })
    }
    fn decode_into(&self, input: &[u8], out: &mut [u8]) -> Result<(), Error> {
        decode1(self, input, out)
    }
    fn decode_x2_into(&self, a: &[u8], b: &[u8], out: &mut [u8]) -> Result<(), Error> {
        decode2(self, a, b, out)
    }
}

// ---------------------------------------------------------------------------
// Multi: one or two symbols per lookup, branch-free on the count.
// ---------------------------------------------------------------------------

/// Table decoder whose entries hold one or two symbols, `B`-bit index.
///
/// Entry layout (`u32`):
/// * bits 0..8   — total bits the entry consumes (Rattle's `totals`), low so
///   the shift can use the raw entry;
/// * bits 8..24  — the two symbol bytes, first in the low byte (stored as a
///   little-endian `u16`, like Rattle's `Step::low` / `store16`);
/// * bits 24..28 — bits of the first symbol alone (for the exact tail);
/// * bits 28..30 — symbol count, 1 or 2 (Rattle's `Step::count`).
pub struct Multi<const B: u32> {
    table: Box<[u32]>,
    kind: Kind,
}

impl<const B: u32> Multi<B> {
    /// Fraction of table entries that hold two symbols. For a stream coded
    /// optimally for this code, it is also the fraction of lookups that
    /// yield a pair.
    pub fn pair_fraction(&self) -> f64 {
        let pairs = self.table.iter().filter(|&&e| e >> 28 == 2).count();
        pairs as f64 / self.table.len() as f64
    }
}

impl<const B: u32> Kernel for Multi<B> {
    const B: u32 = B;
    const W: usize = 2;

    #[inline(always)]
    fn kind(&self) -> Kind {
        self.kind
    }
    #[inline(always)]
    fn lookup(&self, word: u64) -> u64 {
        let i = (word & <Self as Kernel>::MASK) as usize;
        debug_assert!(i < self.table.len());
        // SAFETY: i <= MASK = 2^B - 1 and table.len() == 2^B.
        unsafe { *self.table.get_unchecked(i) as u64 }
    }
    #[inline(always)]
    unsafe fn emit(e: u64, op: *mut u8, pos: usize) -> usize {
        // SAFETY: the caller guarantees pos + 2 <= the buffer's length; the
        // u16 store is unaligned-safe via write_unaligned.
        unsafe { (op.add(pos) as *mut u16).write_unaligned(((e >> 8) as u16).to_le()) };
        pos + (e >> 28) as usize
    }
    #[inline(always)]
    fn tail_step(&self, bits: &mut Bits, out: &mut [u8], pos: usize) -> Result<usize, Error> {
        let e = self.table[(bits.word & <Self as Kernel>::MASK) as usize];
        let total = (e & 0xff) as u64;
        if e >> 28 == 2 && pos + 2 <= out.len() && total <= bits.count {
            out[pos] = (e >> 8) as u8;
            out[pos + 1] = (e >> 16) as u8;
            bits.skip(total);
            Ok(pos + 2)
        } else {
            let l1 = ((e >> 24) & 0xf) as u64;
            if l1 > bits.count {
                return Err(Error::Truncated);
            }
            out[pos] = (e >> 8) as u8;
            bits.skip(l1);
            Ok(pos + 1)
        }
    }
}

impl<const B: u32> Decoder for Multi<B> {
    const NAME: &'static str = "multi";

    fn new(lengths: &[u8; 256]) -> Result<Self, Error> {
        assert!(B >= 1 && B <= MAX_LIMIT as u32);
        let (kind, counts) = shape(lengths, B)?;
        Ok(Multi { table: build_multi(lengths, kind, &counts, B), kind })
    }
    fn decode_into(&self, input: &[u8], out: &mut [u8]) -> Result<(), Error> {
        decode1(self, input, out)
    }
    fn decode_x2_into(&self, a: &[u8], b: &[u8], out: &mut [u8]) -> Result<(), Error> {
        decode2(self, a, b, out)
    }
}

// ---------------------------------------------------------------------------
// Auto: pick by pair fraction.
// ---------------------------------------------------------------------------

/// [`Auto`] uses the pair table for single-stream decoding when at least
/// this fraction of its entries are pairs. Measured crossover on the 2-core
/// Xeon: about 0.12-0.13 (see NOTES.md, "Auto thresholds").
pub const AUTO_PAIR_THRESHOLD: f64 = 0.14;
/// The same for two-stream decoding, where the single-symbol decoder is no
/// longer latency-bound and the pair table must pay for its wider entries
/// and 2-byte stores. Measured crossover: about 0.23.
pub const AUTO_PAIR_THRESHOLD_X2: f64 = 0.25;

/// Picks the single-symbol or the pair table from the code's pair fraction,
/// computed from the lengths in O(B^2) before any table is built, so it
/// builds only the table(s) it will use: below both thresholds only a
/// [`Baseline`], above both only a [`Multi`], in between both (pair for
/// single-stream, single for two-stream). One branch per block.
pub struct Auto<const B: u32> {
    single: Option<Baseline<B>>,
    pair: Option<Multi<B>>,
    pair_x1: bool,
    pair_x2: bool,
}

impl<const B: u32> Auto<B> {
    /// Whether single-stream decoding uses the pair table.
    pub fn is_pair(&self) -> bool {
        self.pair_x1
    }
    /// Whether two-stream decoding uses the pair table.
    pub fn is_pair_x2(&self) -> bool {
        self.pair_x2
    }
}

impl<const B: u32> Decoder for Auto<B> {
    const NAME: &'static str = "auto";

    fn new(lengths: &[u8; 256]) -> Result<Self, Error> {
        assert!(B >= 1 && B <= MAX_LIMIT as u32);
        let (kind, counts) = shape(lengths, B)?;
        let pf = pair_entries(kind, &counts, B) as f64 / (1u64 << B) as f64;
        let (pair_x1, pair_x2) = (pf >= AUTO_PAIR_THRESHOLD, pf >= AUTO_PAIR_THRESHOLD_X2);
        let single = if !pair_x1 || !pair_x2 { Some(Baseline { table: build_single(lengths, kind, &counts, B), kind }) } else { None };
        let pair = if pair_x1 || pair_x2 { Some(Multi { table: build_multi(lengths, kind, &counts, B), kind }) } else { None };
        Ok(Auto { single, pair, pair_x1, pair_x2 })
    }
    fn decode_into(&self, input: &[u8], out: &mut [u8]) -> Result<(), Error> {
        match (&self.pair, &self.single) {
            (Some(d), _) if self.pair_x1 => d.decode_into(input, out),
            (_, Some(d)) => d.decode_into(input, out),
            _ => unreachable!(),
        }
    }
    fn decode_x2_into(&self, a: &[u8], b: &[u8], out: &mut [u8]) -> Result<(), Error> {
        match (&self.pair, &self.single) {
            (Some(d), _) if self.pair_x2 => d.decode_x2_into(a, b, out),
            (_, Some(d)) => d.decode_x2_into(a, b, out),
            _ => unreachable!(),
        }
    }
}

/// Bit-at-a-time canonical decoder used only as a test oracle (independent of
/// the table construction). Reports `Invalid` as soon as the bits read so far
/// are not a prefix of any code, `Truncated` if the input ends first.
pub fn decode_reference(lengths: &[u8; 256], input: &[u8], n: usize) -> Result<Vec<u8>, Error> {
    validate(lengths, MAX_LIMIT as u32)?;
    if n == 0 {
        return Ok(Vec::new());
    }
    let codes = canonical_codes(lengths).ok_or(Error::BadLengths)?;
    let mut out = Vec::with_capacity(n);
    let mut pos = 0usize; // bit position
    let total = input.len() * 8;
    while out.len() < n {
        let mut code = 0u32; // reversed code, LSB-first as read
        let mut found = None;
        for l in 1..=MAX_LIMIT as u32 {
            if pos + l as usize > total {
                return Err(Error::Truncated);
            }
            let at = pos + l as usize - 1;
            let bit = (input[at / 8] >> (at % 8)) & 1;
            code |= (bit as u32) << (l - 1);
            let mask = (1u32 << l) - 1;
            if !(0..256).any(|s| lengths[s] as u32 >= l && codes[s] as u32 & mask == code) {
                return Err(Error::Invalid);
            }
            if let Some(s) = (0..256).find(|&s| lengths[s] as u32 == l && codes[s] as u32 == code) {
                found = Some((s as u8, l));
                break;
            }
        }
        let (s, l) = found.ok_or(Error::Invalid)?;
        out.push(s);
        pos += l as usize;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Rng;

    /// The level-by-level builders (Rattle's widen) equal the direct
    /// per-index construction, and pair_entries equals the table count.
    #[test]
    fn level_builders_match_direct_construction() {
        let mut rng = Rng::new(1);
        for iter in 0..2000 {
            let mut f = [0u64; 256];
            for _ in 0..2 + rng.below(255) {
                let sh = rng.below(24);
                let s = rng.below(256) as usize;
                f[s] = 1 + rng.below(1 << sh);
            }
            let limit = 1 + (iter % 12) as u8;
            if f.iter().filter(|&&x| x > 0).count() > 1 << limit {
                continue;
            }
            let l = limited_lengths(&f, limit);
            for bits in limit as u32..=12 {
                let (kind, counts) = shape(&l, bits).unwrap();
                assert_eq!(kind, validate(&l, bits).unwrap());
                let single = single_entries(&l, kind, bits);
                let t1 = build_single(&l, kind, &counts, bits);
                let tm = build_multi(&l, kind, &counts, bits);
                if kind != Kind::Complete {
                    continue;
                }
                let mut pairs = 0;
                for i in 0..1usize << bits {
                    let (s1, l1) = single[i];
                    assert_eq!(t1[i], l1 as u16 | (s1 as u16) << 8);
                    let (s2, l2) = single[i >> l1];
                    let want = if l1 as u32 + l2 as u32 <= bits {
                        pairs += 1;
                        two(s1, l1 as u32, s2, l2 as u32)
                    } else {
                        one(s1, l1 as u32)
                    };
                    assert_eq!(tm[i], want, "bits {bits} i {i}");
                }
                assert_eq!(pair_entries(kind, &counts, bits), pairs);
            }
        }
    }
}
