//! Synthetic dashboard. Compare exact owned outputs, with all allocations timed.
//! Input consists of already separated fields. No network or disk work is timed.
use std::{collections::HashMap, hint::black_box, time::Instant};
type Row = (String, String);
type Report = (HashMap<String, u64>, Vec<u32>, Vec<usize>);

fn decimal(s: &str) -> Option<u32> {
    let (left, right) = s.split_once('.')?;
    if left.is_empty()
        || right.len() != 2
        || !left
            .bytes()
            .chain(right.bytes())
            .all(|x| x.is_ascii_digit())
    {
        return None;
    }
    left.parse::<u32>()
        .ok()?
        .checked_mul(100)?
        .checked_add(right.parse().ok()?)
}

fn report<const MODE: u8>(rows: &[Row]) -> Report {
    let mut totals = if MODE == 3 {
        HashMap::<String, u64>::with_capacity(rows.len().min(512))
    } else {
        HashMap::<String, u64>::new()
    };
    let mut values = Vec::with_capacity(rows.len());
    let items = rows.iter().map(|(key, amount)| {
        let v = if MODE == 2 || MODE == 4 {
            u32::try_from(zuse::ztext::parse_fixed::<2>(amount.as_bytes()).unwrap()).unwrap()
        } else {
            decimal(amount).unwrap()
        };
        values.push(v);
        (key.as_str(), u64::from(v))
    });
    if MODE == 2 || MODE == 4 {
        totals = zuse::zmap::sum_by_key(items).unwrap();
    } else {
        for (key, v) in items {
            if MODE == 3 {
                if let Some(total) = totals.get_mut(key) {
                    *total += v
                } else {
                    totals.insert(key.to_owned(), v);
                }
            } else {
                *totals.entry(key.to_owned()).or_default() += v
            }
        }
    }
    let ranks = [50, 95, 99].map(|p| (values.len() * p - 1) / 100);
    let (qs, top) = match MODE {
        4 => zuse::zstats::percentiles_with_top(&values, &[50, 95, 99], 10).unwrap(),
        0 => {
            let mut ids: Vec<_> = (0..rows.len()).collect();
            ids.sort_by_key(|&i| std::cmp::Reverse(values[i]));
            let q = ranks.map(|k| values[ids[rows.len() - 1 - k]]).to_vec();
            ids.truncate(10);
            (q, ids)
        }
        3 => {
            let mut ids: Vec<_> = (0..rows.len()).collect();
            let key = |&i: &usize| (std::cmp::Reverse(values[i]), i);
            if ids.len() > 10 {
                ids.select_nth_unstable_by_key(10, key);
                ids.truncate(10)
            }
            ids.sort_unstable_by_key(key);
            let mut start = 0;
            let q = ranks
                .map(|k| {
                    if k >= start {
                        values[start..].select_nth_unstable(k - start);
                        start = k + 1;
                    }
                    values[k]
                })
                .to_vec();
            (q, ids)
        }
        _ => {
            let q = if MODE == 1 {
                zuse::stats::nth_many_u32(&values, &ranks)
            } else {
                zuse::zstats::percentiles(&values, &[50, 95, 99]).unwrap()
            };
            (q, zuse::zsort::page_by(&values, 0, 10, |a, b| b.cmp(a)))
        }
    };
    (totals, qs, top)
}

fn main() {
    let seed = std::env::args()
        .nth(1)
        .map(|v| v.parse::<u64>().unwrap())
        .unwrap_or(167);
    if std::env::args().nth(2).as_deref() == Some("--phase2") {
        return phase_two(seed);
    }
    let methods: [fn(&[Row]) -> Report; 4] = [report::<0>, report::<1>, report::<2>, report::<3>];
    println!("rows,keys,round,stock_ns,existing_ns,combined_ns,tuned_ns");
    for (n, keys) in [
        (32, 8),
        (32, 32),
        (64, 16),
        (512, 16),
        (513, 16),
        (513, 513),
        (24576, 64),
        (24576, 24576),
    ] {
        let mut x = seed;
        let rows: Vec<Row> = (0..n)
            .map(|i| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                let value = (x >> 32) % 4096;
                (
                    format!("endpoint-{:05}", (i * 7919) % keys),
                    format!("{}.{:02}", value / 100, value % 100),
                )
            })
            .collect();
        let expected = methods[0](&rows);
        for f in methods {
            assert_eq!(f(&rows), expected);
        }
        let repeats = if n == 32 { 512 } else { 1 };
        for round in 0..24 {
            let mut times = [0; 4];
            for i in 0..4 {
                let j = (i + round) % 4;
                let now = Instant::now();
                for _ in 0..repeats {
                    black_box(methods[j](black_box(&rows)));
                }
                times[j] = now.elapsed().as_nanos() / repeats;
            }
            println!(
                "{n},{keys},{round},{},{},{},{}",
                times[0], times[1], times[2], times[3]
            );
        }
    }
}

// Same contracts as phase one. Always include allocation, destruction and parsing.
fn phase_two(seed: u64) {
    let methods: [fn(&[Row]) -> Report; 4] = [report::<0>, report::<2>, report::<3>, report::<4>];
    println!("rows,keys,shape,round,stock_ns,phase1_ns,tuned_ns,phase2_ns");
    for (n, keys, shape) in [
        (32, 8, "mixed"),
        (32, 32, "mixed"),
        (64, 16, "mixed"),
        (512, 16, "mixed"),
        (513, 16, "mixed"),
        (513, 513, "mixed"),
        (24576, 64, "mixed"),
        (24576, 24576, "mixed"),
        (24576, 64, "ties"),
        (24576, 64, "wide"),
        (24576, 64, "ascending"),
        (24576, 64, "descending"),
        (24576, 64, "skew"),
        (24576, 64, "outlier"),
    ] {
        let mut x = seed;
        let rows: Vec<Row> = (0..n)
            .map(|i| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                let v = match shape {
                    "ties" => (x >> 32) % 4,
                    "wide" => x >> 32,
                    "ascending" => i as u64,
                    "descending" => (n - i) as u64,
                    "outlier" if i == n / 2 => u32::MAX as u64,
                    _ => (x >> 32) % 4096,
                };
                let id = if shape == "skew" && (x >> 16) % 10 < 9 {
                    0
                } else {
                    (i * 7919) % keys
                };
                (
                    format!("endpoint-{id:05}"),
                    format!("{}.{:02}", v / 100, v % 100),
                )
            })
            .collect();
        let expected = methods[0](&rows);
        for f in methods {
            assert_eq!(f(&rows), expected);
        }
        let repeats = (16384 / n).max(1);
        // Rotate and reverse order to balance neighboring methods.
        for round in 0..24 {
            let mut times = [0; 4];
            for i in 0..4 {
                let j = (if round % 8 < 4 { i } else { 3 - i } + round) % 4;
                let now = Instant::now();
                for _ in 0..repeats {
                    black_box(methods[j](black_box(&rows)));
                }
                times[j] = now.elapsed().as_nanos() / repeats as u128;
            }
            println!(
                "{n},{keys},{shape},{round},{},{},{},{}",
                times[0], times[1], times[2], times[3]
            );
        }
    }
}
