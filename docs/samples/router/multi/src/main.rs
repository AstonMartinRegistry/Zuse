use aho_corasick::AhoCorasick;
use memchr::memmem::Finder;
use std::{fs::read_to_string, hint::black_box, path::PathBuf, time::Instant};

const PATTERNS: [&str; 16] = [
    "std", "packed", "itoa", "select", "copy", "cached", "memchr", "numeric", "place", "finder",
    "zuse", "by", "write", "push", "scalar", "bound",
];

fn compile<'a>(q: &[&'a str]) -> Vec<Finder<'a>> {
    q.iter().map(|s| Finder::new(*s)).collect()
}

#[inline(never)]
fn scan_f(rows: &[String], fs: &[Finder<'_>]) -> usize {
    rows.iter()
        .filter(|s| fs.iter().any(|f| f.find(s.as_bytes()).is_some()))
        .count()
}
#[inline(never)]
fn scan_a(rows: &[String], ac: &AhoCorasick) -> usize {
    rows.iter().filter(|s| ac.is_match(s.as_bytes())).count()
}

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap()).join("docs/samples/coverage/api");
    println!("split,patterns,rows,hits,round,slot,method,reps,ns,checksum");
    for split in ["forward", "reverse"] {
        let mut rows = vec![];
        for kind in ["order8", "text8", "radix8"] {
            let s = read_to_string(root.join(format!("{kind}-{split}.csv"))).unwrap();
            rows.extend(s.lines().map(String::from));
        }
        for n in [1, 4, 16] {
            let mut patterns = PATTERNS[..n].to_vec();
            if std::env::args().nth(2).as_deref() == Some("flip") {
                patterns.reverse();
            }
            let q = patterns.as_slice();
            let fs = compile(q);
            let ac = AhoCorasick::new(q).unwrap();
            let mut hits = 0;
            for s in &rows {
                let yes = q.iter().any(|p| s.contains(p));
                assert_eq!(yes, ac.is_match(s));
                assert_eq!(yes, fs.iter().any(|f| f.find(s.as_bytes()).is_some()));
                hits += yes as usize;
            }
            assert!(hits > 0 && hits < rows.len());
            let run = |mode| match mode {
                0 => scan_f(black_box(&rows), black_box(&fs)),
                1 => scan_a(black_box(&rows), black_box(&ac)),
                2 => scan_f(black_box(&rows), &compile(black_box(q))),
                3 => scan_a(black_box(&rows), &AhoCorasick::new(black_box(q)).unwrap()),
                _ => unreachable!(),
            };
            let names = ["finder_reuse", "ac_reuse", "finder_setup", "ac_setup"];
            for mode in 0..4 {
                for _ in 0..3 {
                    assert_eq!(run(mode), hits);
                }
            }
            for round in 0..12 {
                for slot in 0..4 {
                    let k = if split == "forward" { slot } else { 3 - slot };
                    let mode = ([0, 1, 3, 2][k] + round) % 4;
                    let reps = 12;
                    let start = Instant::now();
                    let mut count = 0;
                    for _ in 0..reps {
                        count += black_box(run(mode));
                    }
                    let ns = start.elapsed().as_nanos();
                    assert_eq!(count, reps * hits);
                    println!(
                        "{split},{n},{},{hits},{round},{slot},{},{reps},{ns},{count}",
                        rows.len(),
                        names[mode]
                    );
                }
            }
        }
    }
}
