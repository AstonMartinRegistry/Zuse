#![forbid(unsafe_code)]
#[path = "../../../../../src/decimal_candidate.rs"]
mod candidate;
use lexical_write_integer::ToLexical;
use std::{fmt::Write, hint::black_box, time::Instant};
fn bench(seed: u32, name: &str, values: &[u32]) {
    let mut expected = String::new();
    for x in values {
        writeln!(expected, "{x}").unwrap()
    }
    let mut out = String::with_capacity(expected.len() + 32);
    let reps = (65536 / values.len()).max(1);
    for round in 0..=24 {
        let mut times = [0; 4 + 1];
        for slot in 0..5 {
            let j = (seed as usize + round + if round % 2 == 0 { slot } else { 4 - slot }) % 5;
            let t = Instant::now();
            for _ in 0..reps {
                out.clear();
                let vals = black_box(values);
                match j {
                    0 => {
                        let mut b = itoa::Buffer::new();
                        for &x in vals {
                            out.push_str(b.format(x));
                            out.push('\n')
                        }
                    }
                    1 => {
                        for &x in vals {
                            itoap::write_to_string(&mut out, x);
                            out.push('\n')
                        }
                    }
                    2 => {
                        let mut b = encoder_itoa::Buffer::new();
                        for &x in vals {
                            out.push_str(b.format(x));
                            out.push('\n')
                        }
                    }
                    3 => {
                        let mut b = [0; 32];
                        for &x in vals {
                            out.push_str(std::str::from_utf8(x.to_lexical(&mut b)).unwrap());
                            out.push('\n')
                        }
                    }
                    _ => candidate::append_u32_lines(&mut out, vals),
                }
                black_box(out.as_str());
            }
            times[j] = t.elapsed().as_nanos();
            assert_eq!(out, expected);
        }
        if round > 0 {
            println!(
                "{seed},{name},{},{reps},{round},{},{},{},{},{}",
                values.len(),
                times[0],
                times[1],
                times[2],
                times[3],
                times[4]
            )
        }
    }
}
fn main() {
    let seed = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../coverage/api");
    let suffix = if seed % 2 == 0 {
        "-forward.csv"
    } else {
        "-reverse.csv"
    };
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(suffix))
        .collect();
    paths.sort();
    assert_eq!(paths.len(), 12);
    let mut rounds = Vec::new();
    let mut times = Vec::new();
    for path in paths {
        for line in std::fs::read_to_string(path).unwrap().lines() {
            let mut row = line.split(',');
            rounds.push(row.nth(2).unwrap().parse().unwrap());
            times.push(row.next().unwrap().parse().unwrap());
        }
    }
    println!("seed,case,values,reps,round,itoa_ns,itoap_ns,encoder_ns,lexical_ns,zuse_ns");
    bench(seed, "round", &rounds);
    bench(seed, "time", &times);
    let mut x = seed;
    for (name, max, n) in [
        ("tiny", 10, 8),
        ("small", 1000, 16384),
        ("medium", 1_000_000, 16384),
        ("full", 0, 16384),
        ("mixed", 1, 16384),
    ] {
        let values: Vec<_> = (0..n)
            .map(|i| {
                x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                match max {
                    0 => x,
                    1 => x % (10u32.pow(i % 9 + 1)),
                    _ => x % max,
                }
            })
            .collect();
        bench(seed, name, &values);
    }
}
