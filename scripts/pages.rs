use std::{hint::black_box, time::Instant};
#[path = "../src/sort.rs"]
mod sort;
fn main() {
    let mut seed = std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    for n in [1024usize, 32768, 131072] {
        for shape in ["random", "duplicates", "ordered", "mostly"] {
            let rows: Vec<_> = (0..n)
                .map(|i| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    match shape {
                        "duplicates" => seed % 16,
                        "ordered" => i as u64,
                        "mostly" if i % 20 != 0 => i as u64,
                        _ => seed,
                    }
                })
                .collect();
            for start in [0, n / 2, n - 50] {
                let mut durations = [vec![], vec![]];
                let mut expected = Vec::new();
                for i in 0..10 {
                    for j in [i % 2, 1 - i % 2] {
                        let data = black_box(&rows);
                        let t = Instant::now();
                        let got = if j == 0 {
                            let mut ids: Vec<_> = (0..n).collect();
                            ids.sort_by_key(|&i| data[i]);
                            ids[start..start + 50].to_vec()
                        } else {
                            sort::page_by(data, start, 50, Ord::cmp)
                        };
                        durations[j].push(t.elapsed().as_nanos());
                        if expected.is_empty() {
                            expected = got
                        } else {
                            assert_eq!(expected, got);
                        }
                    }
                }
                let d = durations.map(|mut v| {
                    v.sort_unstable();
                    (v[4] + v[5]) / 2
                });
                println!(
                    "{n} {shape} {start} {} {} {:.4}",
                    d[0],
                    d[1],
                    d[0] as f64 / d[1] as f64
                );
            }
        }
    }
    println!("ZQ_RESULT: 36 stable page cases, ten paired passes with exact original-index parity");
}
