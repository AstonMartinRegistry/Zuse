use memchr::memmem::{find, Finder};
use std::{hint::black_box, time::Instant};

const N: usize = 2048;
const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
    [1, 0, 2],
    [0, 2, 1],
];
const NAMES: [&str; 3] = ["str_find", "memmem_find", "finder_batch"];

fn step(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 8) as usize
}

fn validate(s: &str, q: &str, expected: Option<usize>) {
    assert_eq!(s.find(q), expected);
    assert_eq!(find(s.as_bytes(), q.as_bytes()), expected);
    assert_eq!(Finder::new(q).find(s.as_bytes()), expected);
}

#[inline(never)]
fn batch(rows: &[String], q: &str, mode: usize) -> usize {
    fn score(i: Option<usize>) -> usize {
        i.map_or(0, |pos| pos + 1)
    }
    match mode {
        0 => rows.iter().map(|s| score(s.find(q))).sum(),
        1 => rows
            .iter()
            .map(|s| score(find(s.as_bytes(), q.as_bytes())))
            .sum(),
        2 => {
            let f = Finder::new(q);
            rows.iter().map(|s| score(f.find(s.as_bytes()))).sum()
        }
        _ => unreachable!(),
    }
}

fn trial(seed: u64, width: usize, q: &str, hit: bool) {
    let near = std::env::args().nth(1).as_deref() == Some("near");
    let mut state = seed;
    let mut expected = 0;
    let alphabet = b"abcdefghijklmnopqrstuvwxyz0123456789 /.-:_";
    let rows: Vec<_> = (0..N)
        .map(|_| {
            let mut buf: Vec<_> = (0..width)
                .map(|_| alphabet[step(&mut state) % alphabet.len()])
                .collect();
            let offset = step(&mut state) % (width - q.len() + 1);
            if near {
                // One mismatched byte per repeated token. Keep all other bytes identical.
                for token in buf.chunks_exact_mut(q.len()) {
                    token.copy_from_slice(q.as_bytes());
                    token[q.len() / 2] = b'#';
                }
            }
            if hit {
                buf[offset..offset + q.len()].copy_from_slice(q.as_bytes());
                expected += offset + 1;
            }
            let s = String::from_utf8(buf).unwrap();
            validate(&s, q, hit.then_some(offset));
            s
        })
        .collect();
    let reps = if width == 32 { 64 } else { 16 };
    for mode in 0..3 {
        for _ in 0..4 {
            assert_eq!(batch(black_box(&rows), black_box(q), mode), expected);
        }
    }
    for round in 0..12 {
        let order = ORDERS[if seed == 17723 {
            round % 6
        } else {
            5 - round % 6
        }];
        for (slot, mode) in order.into_iter().enumerate() {
            let mut total = 0;
            let start = Instant::now();
            for _ in 0..reps {
                total += black_box(batch(black_box(&rows), black_box(q), mode));
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(total, expected * reps);
            println!(
                "{seed},{width},{},{hit},{round},{slot},{},{N},{reps},{ns},{total}",
                q.len(),
                NAMES[mode]
            );
        }
    }
}

fn main() {
    for (s, q, i) in [
        ("", "", Some(0)),
        ("a", "ab", None),
        ("abc", "bc", Some(1)),
        ("é東京東京", "東京", Some(2)),
        ("aaaa", "aa", Some(0)),
        ("a\0b", "\0b", Some(1)),
    ] {
        validate(s, q, i);
    }
    println!("seed,width,query_len,hit,round,slot,method,rows,reps,ns,checksum");
    for seed in [17723, 83129] {
        for width in [32, 512] {
            for q in ["ID", "RequestTimeoutError!"] {
                for hit in [true, false] {
                    trial(seed, width, q, hit);
                }
            }
        }
    }
}
