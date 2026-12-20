#[path = "../src/stats.rs"]
mod candidate;

use std::{hint::black_box, time::Instant};
fn main() {
    let mut x = std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    for n in [16387usize, 65536, 300001] {
        for (base, width) in [
            (0x1000000 - 64, 128),
            (0x7fffffc0, 4096),
            (0, 128),
            (0, 2048),
            (0x7fffffc0, 128),
            (0x7ffffc00, 2048),
            (u32::MAX - 511, 512),
            (0, 65536),
            (0, u32::MAX),
        ] {
            let a: Vec<_> = (0..n)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 17;
                    x ^= x << 5;
                    base + x % width
                })
                .collect();
            let mut sorted = a.clone();
            sorted.sort_unstable();
            for count in [1, 9, 128] {
                let ks: Vec<_> = (0..count).map(|j| n * (2 * j + 1) / (2 * count)).collect();
                let expected: Vec<_> = ks.iter().map(|&k| sorted[k]).collect();
                let mut ts = [vec![], vec![]];
                for p in 0..10 {
                    for j in [p % 2, 1 - p % 2] {
                        let s = Instant::now();
                        let got = if j == 0 {
                            let mut copy = black_box(&a).clone();
                            if ks.len() == 1 {
                                vec![*copy.select_nth_unstable(ks[0]).1]
                            } else {
                                copy.sort_unstable();
                                ks.iter().map(|&k| copy[k]).collect()
                            }
                        } else {
                            candidate::nth_many_clustered_u32(black_box(&a), &ks)
                        };
                        ts[j].push(s.elapsed().as_nanos());
                        assert_eq!(got, expected);
                    }
                }
                let t = ts.map(|mut v| {
                    v.sort_unstable();
                    (v[4] + v[5]) / 2
                });
                println!(
                    "{n} {base} {width} {count} {} {} {:.4}",
                    t[0],
                    t[1],
                    t[0] as f64 / t[1] as f64
                );
            }
        }
    }
    println!("ZQ_RESULT: 81 cells checked against independently sorted ranks");
}
