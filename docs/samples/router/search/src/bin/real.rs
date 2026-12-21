use memchr::memmem::{find, Finder};
use std::{fs::read_to_string, hint::black_box, path::PathBuf, time::Instant};

const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
    [1, 0, 2],
    [0, 2, 1],
];
const NAMES: [&str; 3] = ["str_find", "memmem_find", "finder_batch"];

#[inline(never)]
fn batch(rows: &[String], q: &str, mode: usize) -> usize {
    fn score(i: Option<usize>) -> usize {
        i.map_or(0, |p| p + 1)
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

fn main() {
    let root = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("provide release checkout"),
    );
    println!("dataset,query,seed,rows,hits,bytes,round,slot,method,reps,ns,checksum");
    for (dataset, query) in [
        ("order8", "std"),
        ("text8", "append"),
        ("io8", "zio"),
        ("zio", "self"),
    ] {
        let file = if dataset == "zio" {
            root.join("zio/src/lib.rs")
        } else {
            root.join(format!("docs/samples/coverage/api/{dataset}-forward.csv"))
        };
        let input = read_to_string(file).unwrap();
        let lines: Vec<_> = input.lines().collect();
        for seed in [17723usize, 83129] {
            let rows: Vec<String> = lines
                .iter()
                .cycle()
                .skip(seed % lines.len())
                .take(2048)
                .map(|s| s.to_string())
                .collect();
            let bytes: usize = rows.iter().map(String::len).sum();
            let finder = Finder::new(query);
            let mut hits = 0;
            let mut expected = 0;
            for s in &rows {
                let i = s
                    .as_bytes()
                    .windows(query.len())
                    .position(|w| w == query.as_bytes());
                assert_eq!(s.find(query), i);
                assert_eq!(find(s.as_bytes(), query.as_bytes()), i);
                assert_eq!(finder.find(s.as_bytes()), i);
                if let Some(p) = i {
                    hits += 1;
                    expected += p + 1;
                }
            }
            assert!(hits > 0 && hits < rows.len());
            for mode in 0..3 {
                for _ in 0..4 {
                    assert_eq!(batch(black_box(&rows), black_box(query), mode), expected);
                }
            }
            let reps = 64;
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
                        total += black_box(batch(black_box(&rows), black_box(query), mode));
                    }
                    let ns = start.elapsed().as_nanos();
                    assert_eq!(total, expected * reps);
                    println!("{dataset},{query},{seed},{},{hits},{bytes},{round},{slot},{},{reps},{ns},{total}",rows.len(),NAMES[mode]);
                }
            }
        }
    }
}
