//! In-memory telemetry export. Only synthetic data is used.
#![forbid(unsafe_code)]
use std::{collections::HashMap, fmt::Write, hint::black_box, time::Instant};
use voracious_radix_sort::RadixSort;
use zuse::routing::{self, Rows};
const WORDS: [&[u8]; 16] = [
    b"slow", b"miss", b"timeout", b"reset", b"limit", b"lost", b"backup", b"alert", b"busy",
    b"split", b"delay", b"retry", b"queue", b"empty", b"error", b"warn",
];
#[derive(PartialEq, Eq)]
struct Data {
    readings: Vec<Vec<u8>>,
    labels: Vec<Vec<u8>>,
    ids: Vec<u32>,
    amounts: Vec<(String, String)>,
}
fn make(mut seed: u64, shape: &str) -> Data {
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    let mut data = Data {
        readings: vec![],
        labels: vec![],
        ids: vec![],
        amounts: vec![],
    };
    for i in 0..4096 {
        let changed = shape == "shift" || (shape == "mixed" && i % 3 == 0);
        let mut row = vec![0; if changed { 12 } else { 83 }];
        for chunk in row.chunks_mut(if changed || shape == "random" { 1 } else { 11 }) {
            chunk.fill(next() as u8);
        }
        data.readings.push(row);
        let status = if next() % 5 == 0 {
            "retry"
        } else if changed {
            "正常"
        } else {
            "ok"
        };
        data.labels
            .push(format!("zone-{}-{status}", next() % 1000).into_bytes());
        data.ids.push(if changed { next() } else { next() % 1000 });
        let x = if changed || shape == "wide" {
            next()
        } else {
            next() % 4096
        };
        data.amounts.push((
            format!("sensor-{:02}", next() % 64),
            format!("{}.{:02}", x / 100, x % 100),
        ));
    }
    data
}
type Summary = (HashMap<String, u64>, Vec<u32>, Vec<usize>);
fn stats(data: &Data, mode: u8) -> Summary {
    let mut values = Vec::with_capacity(data.amounts.len());
    let items = data.amounts.iter().map(|(key, s)| {
        let v = if mode == 3 {
            zuse::ztext::parse_fixed::<2>(s.as_bytes()).unwrap() as u32
        } else {
            let (l, r) = s.split_once('.').unwrap();
            l.parse::<u32>().unwrap() * 100 + r.parse::<u32>().unwrap()
        };
        values.push(v);
        (key.as_str(), u64::from(v))
    });
    let totals = if mode == 3 {
        zuse::zmap::sum_by_key(items).unwrap()
    } else {
        let mut m = HashMap::<String, u64>::with_capacity(if mode == 0 { 0 } else { 64 });
        for (key, v) in items {
            if mode != 0 {
                if let Some(total) = m.get_mut(key) {
                    *total += v;
                    continue;
                }
            }
            *m.entry(key.to_owned()).or_default() += v;
        }
        m
    };
    if mode == 3 {
        let (q, ids) = zuse::zstats::percentiles_with_top(&values, &[50, 95, 99], 10).unwrap();
        return (totals, q, ids);
    }
    let n = values.len();
    let ranks = [50, 95, 99].map(|p| (n * p - 1) / 100);
    let mut ids: Vec<_> = (0..n).collect();
    let q = if mode == 0 {
        ids.sort_by_key(|&i| std::cmp::Reverse(values[i]));
        let q = ranks.map(|k| values[ids[n - 1 - k]]).to_vec();
        ids.truncate(10);
        q
    } else {
        let key = |&i: &usize| (std::cmp::Reverse(values[i]), i);
        ids.select_nth_unstable_by_key(10, key);
        ids.truncate(10);
        ids.sort_unstable_by_key(key);
        let mut start = 0;
        ranks
            .map(|k| {
                values[start..].select_nth_unstable(k - start);
                start = k + 1;
                values[k]
            })
            .to_vec()
    };
    (totals, q, ids)
}
fn sorted(rows: &Rows, radix: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(rows.iter().map(Vec::len).sum());
    for row in rows {
        let i = out.len();
        out.extend_from_slice(row);
        if radix {
            out[i..].voracious_sort()
        } else {
            out[i..].sort_unstable()
        }
    }
    out
}
fn main() {
    let seed = std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let a = make(seed ^ 1234567, "regular");
    let b = make(seed ^ 567891, "regular");
    let matcher = daachorse::DoubleArrayAhoCorasick::<u32>::new(WORDS).unwrap();
    let search = |rows: &Rows| {
        rows.iter()
            .map(|r| matcher.find_iter(r).next().is_some())
            .collect::<Vec<_>>()
    };
    let valid = |rows: &Rows| {
        rows.iter()
            .map(|r| smoothutf8::verify(r))
            .collect::<Vec<_>>()
    };
    let decimal = |xs: &[u32]| {
        let mut out = String::with_capacity(xs.len() * 4);
        for &x in xs {
            itoap::write_to_string(&mut out, x);
            out.push('\n');
        }
        out
    };
    let start = Instant::now();
    let sr = routing::sort(|r| sorted(r, true), &[&a.readings, &b.readings]);
    let vr = routing::utf8(valid, &[&a.labels, &b.labels]);
    let qr = routing::search(&WORDS, search, &[&a.labels, &b.labels]);
    let dr = routing::decimal(decimal, &[&a.ids, &b.ids]);
    let inner = start.elapsed().as_nanos();
    let execute = |d: &Data, mode: u8| {
        let d = black_box(d);
        let x = if mode >= 2 {
            (
                sr.run(&d.readings),
                vr.run(&d.labels),
                qr.run(&d.labels),
                dr.run(&d.ids),
            )
        } else if mode == 1 {
            (
                sorted(&d.readings, true),
                valid(&d.labels),
                search(&d.labels),
                decimal(&d.ids),
            )
        } else {
            let mut lines = String::new();
            for x in &d.ids {
                writeln!(lines, "{x}").unwrap();
            }
            (
                sorted(&d.readings, false),
                d.labels
                    .iter()
                    .map(|x| std::str::from_utf8(x).is_ok())
                    .collect(),
                d.labels
                    .iter()
                    .map(|x| WORDS.iter().any(|w| x.windows(w.len()).any(|v| v == *w)))
                    .collect(),
                lines,
            )
        };
        (x, stats(d, mode))
    };
    // Profile whole batches using sampled row structure and amount width.
    // No access to the generator label or benchmark timings on held-out data.
    let classify = |d: &Data| {
        if d.readings.is_empty() {
            return None;
        }
        let step = (d.readings.len() / 16).max(1);
        d.readings
            .iter()
            .zip(&d.amounts)
            .step_by(step)
            .all(|(row, (_, v))| {
                row.len() >= 24 && row.len() <= 256 && row[..4] == [row[0]; 4] && v.len() <= 6
            })
            .then_some(d.readings.len())
    };
    let plan =
        zuse::route::Route::calibrate(classify, |d| execute(d, 1), |d| execute(d, 3), &[&a, &b]);
    let setup = start.elapsed().as_nanos();
    println!("seed,shape,round,inner_ns,setup_ns,sort,utf8,search,decimal,guard,stock_ns,tuned_ns,routes_ns,combined_ns,adaptive_ns");
    for shape in ["regular", "mixed", "shift", "random", "wide"] {
        let d = make(seed, shape);
        let run = |i: u8| if i == 4 { plan.run(&d) } else { execute(&d, i) };
        let expected = run(0);
        for i in 1..5 {
            assert!(run(i) == expected);
        }
        for round in 0..30 {
            let mut ns = [0; 5];
            for slot in 0..5 {
                let j = (round + if round % 10 < 5 { slot } else { 4 - slot }) % 5;
                let start = Instant::now();
                for _ in 0..4 {
                    black_box(run(j as u8));
                }
                ns[j] = start.elapsed().as_nanos() / 4;
            }
            println!(
                "{seed},{shape},{round},{inner},{setup},{},{},{},{},{},{},{},{},{},{}",
                sr.uses_candidate(&d.readings),
                vr.uses_candidate(&d.labels),
                qr.uses_candidate(&d.labels),
                dr.uses_candidate(&d.ids),
                plan.uses_candidate(&d),
                ns[0],
                ns[1],
                ns[2],
                ns[3],
                ns[4]
            );
        }
    }
}
