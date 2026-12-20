//! Decode throughput of every decoder, single- and two-stream.
//! Output: `case,variant,median_ns,min_ns,iterations` per line; lines starting
//! with `#` are informational (entropy, coded size, pair fraction, MB/s).
//! `--quick` shortens the run.
//!
//! Sections:
//! 1. decode only, ~1 MiB blocks (256 KiB with --quick), table prebuilt;
//! 2. Auto-threshold sweep: skewed data near 6.3-7 bits/byte, where the pair
//!    fraction crosses from ~0.3 to 0 (case names carry the pair fraction);
//! 3. table build + decode, at 4 KiB, 64 KiB and 1 MiB blocks.

use huffman::data;
use huffman::*;
use std::hint::black_box;
use std::time::Instant;

fn time<F: FnMut()>(mut f: F, reps: usize, inner: usize) -> (u128, u128) {
    for _ in 0..inner.max(2) {
        f(); // warmup
    }
    let mut v: Vec<u128> = (0..reps)
        .map(|_| {
            let t = Instant::now();
            for _ in 0..inner {
                f();
            }
            t.elapsed().as_nanos() / inner as u128
        })
        .collect();
    v.sort_unstable();
    (v[v.len() / 2], v[0])
}

fn report(case: &str, variant: &str, (med, min): (u128, u128), reps: usize, bytes: usize) {
    println!("{case},{variant},{med},{min},{reps}");
    println!("# {case},{variant},{:.0} MB/s", bytes as f64 / med as f64 * 1e3);
}

struct Block {
    e1: Encoded,
    e2: Encoded2,
}

impl Block {
    fn new(d: &[u8]) -> Self {
        let b = Block { e1: encode(d), e2: encode_x2(d) };
        // Check once so a broken decoder can't post a time.
        assert_eq!(Baseline::<11>::new(&b.e1.lengths).unwrap().decode(&b.e1.bits, b.e1.n).unwrap(), d);
        assert_eq!(Multi::<11>::new(&b.e1.lengths).unwrap().decode(&b.e1.bits, b.e1.n).unwrap(), d);
        assert_eq!(Auto::<11>::new(&b.e1.lengths).unwrap().decode(&b.e1.bits, b.e1.n).unwrap(), d);
        assert_eq!(Baseline::<11>::new(&b.e2.lengths).unwrap().decode_x2(&b.e2).unwrap(), d);
        assert_eq!(Multi::<11>::new(&b.e2.lengths).unwrap().decode_x2(&b.e2).unwrap(), d);
        b
    }
}

/// Decode only (table prebuilt).
fn dec1<D: Decoder>(case: &str, v: &str, b: &Block, reps: usize, inner: usize) {
    let d = D::new(&b.e1.lengths).unwrap();
    let mut out = vec![0u8; b.e1.n];
    let t = time(|| d.decode_into(black_box(&b.e1.bits), black_box(&mut out)).unwrap(), reps, inner);
    black_box(&out);
    report(case, v, t, reps, b.e1.n);
}

fn dec2<D: Decoder>(case: &str, v: &str, b: &Block, reps: usize, inner: usize) {
    let d = D::new(&b.e2.lengths).unwrap();
    let mut out = vec![0u8; b.e2.n];
    let t = time(|| d.decode_x2_into(black_box(&b.e2.a), black_box(&b.e2.b), black_box(&mut out)).unwrap(), reps, inner);
    black_box(&out);
    report(case, v, t, reps, b.e2.n);
}

/// Table build + decode.
fn build1<D: Decoder>(case: &str, v: &str, b: &Block, reps: usize, inner: usize) {
    let mut out = vec![0u8; b.e1.n];
    let t = time(
        || {
            let d = D::new(black_box(&b.e1.lengths)).unwrap();
            d.decode_into(black_box(&b.e1.bits), black_box(&mut out)).unwrap()
        },
        reps,
        inner,
    );
    black_box(&out);
    report(case, v, t, reps, b.e1.n);
}

fn build2<D: Decoder>(case: &str, v: &str, b: &Block, reps: usize, inner: usize) {
    let mut out = vec![0u8; b.e2.n];
    let t = time(
        || {
            let d = D::new(black_box(&b.e2.lengths)).unwrap();
            d.decode_x2_into(black_box(&b.e2.a), black_box(&b.e2.b), black_box(&mut out)).unwrap()
        },
        reps,
        inner,
    );
    black_box(&out);
    report(case, v, t, reps, b.e2.n);
}

fn describe(name: &str, d: &[u8], b: &Block) {
    println!(
        "# {name}: n={} entropy={:.2} bits/B coded={:.2} bits/B pairs11={:.3} pairs12={:.3} auto11={}",
        d.len(),
        data::byte_entropy(d).abs(),
        b.e1.bits.len() as f64 * 8.0 / d.len().max(1) as f64,
        Multi::<11>::new(&b.e1.lengths).unwrap().pair_fraction(),
        Multi::<12>::new(&b.e1.lengths).unwrap().pair_fraction(),
        if Auto::<11>::new(&b.e1.lengths).unwrap().is_pair() { "pair" } else { "single" },
    );
}

fn main() {
    let quick = std::env::args().any(|a| a == "--quick");
    let n = if quick { 1 << 18 } else { 1 << 20 };
    let (reps, inner) = if quick { (11, 2) } else { (21, 3) };
    println!("case,variant,median_ns,min_ns,iterations");

    // 1. Decode only.
    let sets: Vec<(&str, Vec<u8>)> = vec![
        ("skewed_h1", data::skewed(n, 1.0, 1)),
        ("skewed_h2", data::skewed(n, 2.0, 2)),
        ("skewed_h4", data::skewed(n, 4.0, 3)),
        ("skewed_h6", data::skewed(n, 6.0, 4)),
        ("english", data::english(n, 5)),
        ("constant", data::constant(n, b'a')),
        ("uniform", data::uniform(n, 6)),
    ];
    for (name, d) in &sets {
        let b = Block::new(d);
        describe(name, d, &b);
        dec1::<Baseline<11>>(name, "base11", &b, reps, inner);
        dec1::<Multi<11>>(name, "multi11", &b, reps, inner);
        dec1::<Multi<12>>(name, "multi12", &b, reps, inner);
        dec1::<Auto<11>>(name, "auto11", &b, reps, inner);
        dec2::<Baseline<11>>(name, "x2_base11", &b, reps, inner);
        dec2::<Multi<11>>(name, "x2_multi11", &b, reps, inner);
        dec2::<Auto<11>>(name, "x2_auto11", &b, reps, inner);
    }

    // 2. Auto threshold sweep (single and two-stream, base vs multi).
    let sweep_n = n / 2;
    for h in [6.3, 6.5, 6.6, 6.7, 6.8, 6.9, 7.0] {
        let d = data::skewed(sweep_n, h, 40);
        let b = Block::new(&d);
        let pf = Multi::<11>::new(&b.e1.lengths).unwrap().pair_fraction();
        let name = format!("sweep_h{h}_pf{pf:.3}");
        describe(&name, &d, &b);
        dec1::<Baseline<11>>(&name, "base11", &b, reps, inner);
        dec1::<Multi<11>>(&name, "multi11", &b, reps, inner);
        dec2::<Baseline<11>>(&name, "x2_base11", &b, reps, inner);
        dec2::<Multi<11>>(&name, "x2_multi11", &b, reps, inner);
    }

    // 3. Build + decode at several block sizes.
    for &size in &[4usize << 10, 64 << 10, 1 << 20] {
        for (kind, d) in [
            ("english", data::english(size, 7)),
            ("skewed_h6", data::skewed(size, 6.0, 8)),
            ("uniform", data::uniform(size, 9)),
        ] {
            let b = Block::new(&d);
            let name = format!("{kind}@{}KiB+build", size >> 10);
            // Keep each timed region well above timer resolution.
            let inner_s = (inner * (1 << 20) / size).clamp(inner, 256);
            build1::<Baseline<11>>(&name, "base11", &b, reps, inner_s);
            build1::<Multi<11>>(&name, "multi11", &b, reps, inner_s);
            build1::<Auto<11>>(&name, "auto11", &b, reps, inner_s);
            build2::<Baseline<11>>(&name, "x2_base11", &b, reps, inner_s);
            build2::<Multi<11>>(&name, "x2_multi11", &b, reps, inner_s);
            build2::<Auto<11>>(&name, "x2_auto11", &b, reps, inner_s);
        }
    }

    // Table construction alone (english code).
    let enc = encode(&data::english(n, 5));
    let (r, i) = (reps, 20);
    let t = time(|| drop(black_box(Baseline::<11>::new(black_box(&enc.lengths)))), r, i);
    println!("table_build,base11,{},{},{r}", t.0, t.1);
    let t = time(|| drop(black_box(Multi::<11>::new(black_box(&enc.lengths)))), r, i);
    println!("table_build,multi11,{},{},{r}", t.0, t.1);
    let t = time(|| drop(black_box(Multi::<12>::new(black_box(&enc.lengths)))), r, i);
    println!("table_build,multi12,{},{},{r}", t.0, t.1);
    let t = time(|| drop(black_box(Auto::<11>::new(black_box(&enc.lengths)))), r, i);
    println!("table_build,auto11,{},{},{r}", t.0, t.1);
}
