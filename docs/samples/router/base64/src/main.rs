#![forbid(unsafe_code)]
use base64::{engine::general_purpose::STANDARD as A, Engine as _};
use base64_simd::{Out, STANDARD as C};
use old::{engine::general_purpose::STANDARD as B, Engine as _};
use std::{fs, hint::black_box, time::Instant};
fn work<const M: usize, const D: bool>(s: &[u8], out: &mut [u8]) -> Option<usize> {
    match (M, D) {
        (0, false) => A.encode_slice(s, out).ok(),
        (1, false) => B.encode_slice(s, out).ok(),
        (2, false) => Some(C.encode(s, Out::from_slice(out)).len()),
        (0, true) => A.decode_slice(s, out).ok(),
        (1, true) => B.decode_slice(s, out).ok(),
        (2, true) => C.decode(s, Out::from_slice(out)).ok().map(|x| x.len()),
        _ => unreachable!(),
    }
}
fn check(s: &[u8], valid: bool) {
    let mut out = vec![0; s.len() + 8];
    let a = work::<0, true>(s, &mut out).map(|n| out[..n].to_vec());
    assert_eq!(a.is_some(), valid);
    for j in [1, 2] {
        let len = if j == 1 {
            work::<1, true>(s, &mut out)
        } else {
            work::<2, true>(s, &mut out)
        };
        assert_eq!(len.map(|n| out[..n].to_vec()), a, "{:?}", s);
    }
}
fn validate() {
    for s in [
        "A", "AA", "AAA", "A===", "=AAA", "AA=A", "AQ===", "AQ==\n", "AQ== ", "AQ==AQ==", "AB==",
        "AAB=", "A-A=", "___=", "AAAA!AAA",
    ] {
        check(s.as_bytes(), false)
    }
    let data: Vec<_> = (0..=255u8).cycle().take(1024).collect();
    for i in 0..=1024 {
        let s = A.encode(&data[..i]);
        assert_eq!(s, B.encode(&data[..i]));
        assert_eq!(s, C.encode_to_string(&data[..i]));
        check(s.as_bytes(), true);
        assert_eq!(A.decode(&s).unwrap(), data[..i]);
        if i > 0 {
            let mut bad = s.into_bytes();
            let pos = i * 31 % bad.len();
            bad[pos] = 255;
            check(&bad, false)
        }
    }
}
fn batch<const M: usize, const D: bool>(src: &[u8], dest: &mut [u8], si: usize, so: usize) {
    for (s, d) in src.chunks_exact(si).zip(dest.chunks_exact_mut(so)) {
        assert_eq!(work::<M, D>(s, d), Some(so));
    }
}
fn bench<const D: bool>(data: &[u8], n: usize, seed: u64) {
    let count = (262144 / n).max(4);
    let k = n.div_ceil(3) * 4;
    let mut plain = Vec::new();
    let mut encoded = Vec::new();
    let mut state = seed;
    for _ in 0..count {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let pos = state as usize % (data.len() + 1 - n);
        let s = &data[pos..pos + n];
        plain.extend_from_slice(s);
        encoded.extend_from_slice(A.encode(s).as_bytes());
    }
    let (src, expected, si, so, mode) = if D {
        (&encoded, &plain, k, n, "decode")
    } else {
        (&plain, &encoded, n, k, "encode")
    };
    let mut dest = vec![0; expected.len()];
    for r in 0..30 {
        let mut ns = [0; 3];
        for m in [
            [0, 1, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
            [1, 0, 2],
            [0, 2, 1],
        ][r % 6]
        {
            dest.fill(255);
            let t = Instant::now();
            match m {
                0 => batch::<0, D>(src, &mut dest, si, so),
                1 => batch::<1, D>(src, &mut dest, si, so),
                _ => batch::<2, D>(src, &mut dest, si, so),
            }
            black_box(&dest);
            ns[m] = t.elapsed().as_nanos();
            assert_eq!(&dest, expected);
        }
        if r >= 6 {
            println!(
                "{seed},{mode},{n},{count},{r},{},{},{},{}",
                r % 6,
                ns[0],
                ns[1],
                ns[2]
            );
        }
    }
}
fn main() {
    validate();
    let mut args = std::env::args().skip(1);
    let mut paths = fs::read_dir(args.next().unwrap())
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|v| v == "csv"))
        .collect::<Vec<_>>();
    paths.sort();
    assert_eq!(paths.len(), 24);
    let data = paths
        .iter()
        .flat_map(|p| fs::read(p).unwrap())
        .collect::<Vec<_>>();
    let seed = args.next().unwrap().parse().unwrap();
    println!("seed,mode,bytes,count,round,order,base64_023_ns,base64_022_ns,simd_ns");
    for n in [8, 16, 24, 32, 64, 127, 1024, 4096, 65536] {
        bench::<false>(&data, n, seed);
        bench::<true>(&data, n, seed);
    }
}
