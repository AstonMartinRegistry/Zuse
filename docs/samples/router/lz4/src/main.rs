#![forbid(unsafe_code)]
use lz4_flex::block;
use std::{fs, hint::black_box, time::Instant};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
type Decoder = fn(&[u8], &mut [u8]) -> Option<usize>;
const METHODS: [(&str, Decoder); 3] = [
    ("rust", decode::<false>),
    ("bulk", decode::<true>),
    ("flex", |src, dst| block::decompress_into(src, dst).ok()),
];

fn length(src: &mut &[u8], nibble: u8) -> Option<usize> {
    let mut n = nibble as usize;
    if n == 15 {
        loop {
            let (&b, tail) = src.split_first()?;
            *src = tail;
            n = n.checked_add(b as usize)?;
            if b != 255 {
                break;
            }
        }
    }
    Some(n)
}

// Independent raw LZ4 block decoder for known valid blocks, no dictionary.
fn decode<const BULK: bool>(mut src: &[u8], dst: &mut [u8]) -> Option<usize> {
    let mut p = 0usize;
    loop {
        let (&token, rest) = src.split_first()?;
        src = rest;
        let lit = length(&mut src, token >> 4)?;
        let (bytes, rest) = src.split_at_checked(lit)?;
        dst[p..].get_mut(..lit)?.copy_from_slice(bytes);
        p += lit;
        if rest.is_empty() {
            return Some(p);
        }
        let (offset, rest) = rest.split_first_chunk::<2>()?;
        src = rest;
        let distance = u16::from_le_bytes(*offset) as usize;
        if distance == 0 || distance > p {
            return None;
        }
        let n = length(&mut src, token & 15)?.checked_add(4)?;
        if n > dst.len() - p {
            return None;
        }
        let end = p + n;
        if BULK {
            let start = p - distance;
            if distance == 1 {
                let b = dst[start];
                dst[p..end].fill(b);
            } else {
                // Each copy extends the available periodic prefix.
                while p < end {
                    let take = (p - start).min(end - p);
                    dst.copy_within(start..start + take, p);
                    p += take;
                }
            }
        } else {
            for i in p..end {
                dst[i] = dst[i - distance];
            }
        }
        p = end;
    }
}

fn verify(encoded: &[u8], plain: &[u8], spare: usize) {
    for (name, f) in METHODS {
        let mut buf = vec![0xa5; plain.len() + spare];
        assert_eq!(f(encoded, &mut buf), Some(plain.len()), "{name}");
        assert_eq!(&buf[..plain.len()], plain, "{name}");
        if !plain.is_empty() {
            assert!(f(encoded, &mut buf[..plain.len() - 1]).is_none(), "{name}");
        }
    }
}

fn edges() {
    // Fixed wire examples independent of the crate encoder.
    for (wire, raw) in [
        (&b"\x00"[..], &b""[..]),
        (b"\x30cat", b"cat"),
        (b"\x14x\x01\x00\x50abcde", b"xxxxxxxxxabcde"),
        (b"\x34abc\x03\x00\x5012345", b"abcabcabcab12345"),
    ] {
        verify(wire, raw, 0);
    }
    for n in [
        0, 1, 4, 5, 12, 14, 15, 16, 18, 19, 34, 35, 269, 270, 271, 525, 65535, 65536, 65537,
    ] {
        for period in [1, 3, 17, 251] {
            let raw: Vec<_> = (0..n).map(|i| (i % period) as u8).collect();
            let wire = block::compress(&raw);
            for spare in [0, 64] {
                verify(&wire, &raw, spare);
            }
        }
    }
}

fn batch(f: Decoder, blocks: &[(Vec<u8>, usize)], buf: &mut [u8], spare: usize, loops: usize) {
    for _ in 0..loops {
        for (wire, n) in blocks {
            let dst = &mut buf[..*n + spare];
            let written = f(black_box(wire), black_box(&mut *dst)).unwrap();
            assert_eq!(written, *n);
            black_box(&dst[..written]);
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let trial = match &args[..] {
        [s] if s == "check" => None,
        [s, r, l, o] if s == "measure" => {
            let r: usize = r.parse().unwrap();
            let l: usize = l.parse().unwrap();
            let o: usize = o.parse().unwrap();
            assert!(r > 0 && r % 6 == 0 && l > 0 && o < 6);
            Some((r, l, o))
        }
        _ => panic!("check | measure ROUNDS_MULTIPLE_OF_6 LOOPS ORDER_0_TO_5"),
    };
    edges();
    let orders = [
        [0, 1, 2],
        [2, 1, 0],
        [1, 2, 0],
        [0, 2, 1],
        [2, 0, 1],
        [1, 0, 2],
    ];
    if trial.is_some() {
        println!("file,chunk,spare,blocks,raw_bytes,wire_bytes,round,position,method,loops,ns");
    }
    for (file, size) in [("globs/paths.txt", 10814), ("valid/confirm.csv", 33419)] {
        let raw = fs::read(format!("{ROOT}/{file}")).unwrap();
        assert_eq!(raw.len(), size);
        for chunk in [128, 4096] {
            let blocks: Vec<_> = raw
                .chunks(chunk)
                .map(|b| (block::compress(b), b.len()))
                .collect();
            let wire_bytes: usize = blocks.iter().map(|b| b.0.len()).sum();
            for spare in [0, 64] {
                for ((wire, _), plain) in blocks.iter().zip(raw.chunks(chunk)) {
                    verify(wire, plain, spare);
                }
                let Some((rounds, loops, offset)) = trial else {
                    println!("ok {file} chunk={chunk} spare={spare} blocks={} raw={size} wire={wire_bytes}",blocks.len());
                    continue;
                };
                let mut buf = vec![0; chunk + spare];
                for (_, f) in METHODS {
                    batch(f, &blocks, &mut buf, spare, 10);
                }
                for round in 0..rounds {
                    let mut times = Vec::with_capacity(3);
                    for i in orders[(round + offset) % 6] {
                        let (name, f) = METHODS[i];
                        let start = Instant::now();
                        batch(f, &blocks, &mut buf, spare, loops);
                        times.push((name, start.elapsed().as_nanos()));
                    }
                    for (pos, (name, ns)) in times.into_iter().enumerate() {
                        println!("{file},{chunk},{spare},{},{size},{wire_bytes},{round},{pos},{name},{loops},{ns}",blocks.len());
                    }
                }
            }
        }
    }
}
