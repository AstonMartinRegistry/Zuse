#![forbid(unsafe_code)]
#[path = "../../../../../src/bytesort_candidate.rs"]
mod candidate;
use std::{hint::black_box, time::Instant};
use voracious_radix_sort::RadixSort;

type Rows = Vec<Vec<u8>>;
type Method = fn(&[u8], &mut Vec<u8>);
fn copy_then(row: &[u8], out: &mut Vec<u8>, f: impl FnOnce(&mut [u8])) {
    let i = out.len();
    out.extend_from_slice(row);
    f(&mut out[i..]);
}
fn counting(row: &[u8], out: &mut Vec<u8>) {
    let mut counts = [0usize; 256];
    for &b in row {
        counts[b as usize] += 1;
    }
    for (b, c) in counts.into_iter().enumerate() {
        if c != 0 {
            out.resize(out.len() + c, b as u8);
        }
    }
}
const METHODS: [(&str, Method); 7] = [
    ("std", |x, y| copy_then(x, y, <[u8]>::sort_unstable)),
    ("voracious", |x, y| {
        copy_then(x, y, RadixSort::voracious_sort)
    }),
    ("blazing", |x, y| copy_then(x, y, blazing_radix::radix_sort)),
    ("tessera", |x, y| copy_then(x, y, tessera_order::sort::<u8>)),
    ("turbo", |x, y| copy_then(x, y, turbosort::sort)),
    ("counting", counting),
    ("zuse", candidate::append_sorted_bytes),
];

fn make(mut seed: u64, width: usize) -> Rows {
    (0..(32768 / width).max(1))
        .map(|_| {
            (0..width)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    (seed >> 56) as u8
                })
                .collect()
        })
        .collect()
}
fn cases(seed: u64) -> Vec<(&'static str, Rows)> {
    let mut cases = vec![];
    for (name, width) in [
        ("tiny", 12),
        ("random39", 39),
        ("random48", 48),
        ("random79", 79),
        ("random257", 257),
        ("random3073", 3073),
        ("random255", 255),
        ("random256", 256),
        ("random4096", 4096),
        ("large", 65537),
    ] {
        cases.push((name, make(seed, width)));
    }
    let mut order = make(seed, 4096);
    for r in &mut order {
        r.sort_unstable()
    }
    cases.push(("ascending4096", order.clone()));
    for r in &mut order {
        r.reverse()
    }
    cases.push(("descending4096", order));
    let mut clusters = make(seed, 48);
    for r in &mut clusters {
        for g in r.chunks_mut(16) {
            let b = g[0];
            g.fill(b);
        }
    }
    cases.push(("clustered48", clusters.clone()));
    for r in &mut clusters {
        r[47] ^= 255;
    }
    cases.push(("broken_clusters", clusters));
    for (name, width, run) in [
        ("clustered39x7", 39, 7),
        ("clustered83x11", 83, 11),
        ("clustered197x19", 197, 19),
        ("clustered277x9", 277, 9),
    ] {
        let mut rows = make(seed, width);
        for r in &mut rows {
            for chunk in r.chunks_mut(run) {
                let v = chunk[0];
                chunk.fill(v)
            }
        }
        cases.push((name, rows));
    }
    let mut few = make(seed, 4096);
    for r in &mut few {
        for v in r {
            *v &= 3;
        }
    }
    cases.push(("four_values", few));
    cases
}
fn run(rows: &Rows, method: Method, out: &mut Vec<u8>) {
    out.clear();
    for row in rows {
        method(row, out);
    }
}
fn verify(rows: &Rows) {
    let mut reference = vec![];
    run(rows, METHODS[0].1, &mut reference);
    let mut out = Vec::with_capacity(reference.len());
    for (name, m) in METHODS {
        run(rows, m, &mut out);
        assert_eq!(out, reference, "{name}");
    }
}
fn main() {
    let seed = std::env::args()
        .nth(1)
        .expect("decimal seed")
        .parse::<u64>()
        .unwrap();
    assert_ne!(seed, 0);
    let sets = cases(seed);
    for (_, rows) in &sets {
        verify(rows)
    }
    if std::env::args().nth(2).as_deref() == Some("--check") {
        return;
    }
    println!("seed,case,bytes,reps,round,slot,method,ns");
    for (name, rows) in sets {
        let n = rows.iter().map(Vec::len).sum::<usize>();
        let mut out = Vec::with_capacity(n);
        for round in 0..28 {
            for slot in 0..7 {
                let j = (round + if round % 14 < 7 { slot } else { 6 - slot }) % 7;
                let (label, method) = METHODS[j];
                let begin = Instant::now();
                for _ in 0..4 {
                    run(black_box(&rows), method, &mut out);
                    black_box(out.as_slice());
                }
                let elapsed = begin.elapsed().as_nanos();
                println!("{seed},{name},{n},4,{round},{slot},{label},{elapsed}");
            }
        }
    }
}
#[cfg(test)]
#[test]
fn matched_controls() {
    for seed in [0xe37c_8b36_39ab_047f, 0xb531_12cd_a7e3_0981, 0x31a8d90b72] {
        for (_, rows) in cases(seed) {
            verify(&rows)
        }
    }
}
