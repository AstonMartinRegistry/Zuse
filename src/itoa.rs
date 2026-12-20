//! Integer formatting with the same output as `Display` (`to_string()`, `write!("{}")`), without the
//! `fmt::Formatter` machinery: 2-digit lookup table into a stack buffer.

const LUT: &[u8; 200] = b"0001020304050607080910111213141516171819\
2021222324252627282930313233343536373839\
4041424344454647484950515253545556575859\
6061626364656667686970717273747576777879\
8081828384858687888990919293949596979899";

pub struct Buffer {
    b: [u8; 40],
}

impl Default for Buffer {
    fn default() -> Self {
        Buffer { b: [0; 40] }
    }
}

#[inline]
fn write_u64(buf: &mut [u8; 40], mut v: u64) -> usize {
    let mut cur = 40;
    while v >= 10_000 {
        let rem = (v % 10_000) as usize;
        v /= 10_000;
        let (hi, lo) = (rem / 100 * 2, rem % 100 * 2);
        cur -= 4;
        buf[cur..cur + 2].copy_from_slice(&LUT[hi..hi + 2]);
        buf[cur + 2..cur + 4].copy_from_slice(&LUT[lo..lo + 2]);
    }
    let mut v = v as usize;
    if v >= 100 {
        let lo = v % 100 * 2;
        v /= 100;
        cur -= 2;
        buf[cur..cur + 2].copy_from_slice(&LUT[lo..lo + 2]);
    }
    if v >= 10 {
        let d = v * 2;
        cur -= 2;
        buf[cur..cur + 2].copy_from_slice(&LUT[d..d + 2]);
    } else {
        cur -= 1;
        buf[cur] = b'0' + v as u8;
    }
    cur
}

#[inline]
fn write_u128(buf: &mut [u8; 40], mut v: u128) -> usize {
    if v <= u64::MAX as u128 {
        return write_u64(buf, v as u64);
    }
    // peel 19-digit chunks
    let mut cur = 40;
    while v > u64::MAX as u128 {
        let rem = (v % 10_000_000_000_000_000_000) as u64;
        v /= 10_000_000_000_000_000_000;
        let mut t = [0u8; 40];
        let s = write_u64(&mut t, rem);
        let len = 40 - s;
        cur -= 19;
        buf[cur..cur + 19 - len].fill(b'0');
        buf[cur + 19 - len..cur + 19].copy_from_slice(&t[s..]);
    }
    let mut t = [0u8; 40];
    let s = write_u64(&mut t, v as u64);
    let len = 40 - s;
    cur -= len;
    buf[cur..cur + len].copy_from_slice(&t[s..]);
    cur
}

pub trait Integer: Copy {
    #[doc(hidden)]
    fn write(self, buf: &mut [u8; 40]) -> usize;
}
macro_rules! uimpl { ($($t:ty),*) => {$(
    impl Integer for $t { #[inline] fn write(self, b: &mut [u8; 40]) -> usize { write_u64(b, self as u64) } }
)*}; }
macro_rules! iimpl { ($($t:ty),*) => {$(
    impl Integer for $t { #[inline] fn write(self, b: &mut [u8; 40]) -> usize {
        let mut c = write_u64(b, self.unsigned_abs() as u64);
        if self < 0 { c -= 1; b[c] = b'-'; }
        c
    } }
)*}; }
uimpl!(u8, u16, u32, u64, usize);
iimpl!(i8, i16, i32, i64, isize);
impl Integer for u128 {
    fn write(self, b: &mut [u8; 40]) -> usize {
        write_u128(b, self)
    }
}
impl Integer for i128 {
    fn write(self, b: &mut [u8; 40]) -> usize {
        let mut c = write_u128(b, self.unsigned_abs());
        if self < 0 {
            c -= 1;
            b[c] = b'-';
        }
        c
    }
}

impl Buffer {
    pub fn new() -> Self {
        Self::default()
    }
    #[inline]
    pub fn format<I: Integer>(&mut self, i: I) -> &str {
        let s = i.write(&mut self.b);
        // Downstream implementations of Integer can supply arbitrary bytes.
        core::str::from_utf8(&self.b[s..]).expect("Integer must write UTF-8")
    }
}

/// Same as `out.push_str(&i.to_string())` / `write!(out, "{}", i)`.
#[inline]
pub fn push<I: Integer>(out: &mut String, i: I) {
    let mut b = Buffer::new();
    out.push_str(b.format(i));
}

/// Same as `i.to_string()`.
#[inline]
pub fn to_string<I: Integer>(i: I) -> String {
    let mut b = Buffer::new();
    String::from(b.format(i))
}
