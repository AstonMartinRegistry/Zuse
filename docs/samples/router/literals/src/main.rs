use globset::{GlobBuilder, GlobSetBuilder};
use std::{hint::black_box, time::Instant};
fn time(f: impl Fn(&str, &mut Vec<usize>), paths: &[&str], loops: usize) -> u128 {
    let mut ids = Vec::with_capacity(32);
    let t = Instant::now();
    for _ in 0..loops {
        for &s in black_box(paths) {
            f(black_box(s), &mut ids);
            black_box(ids.as_slice());
        }
    }
    t.elapsed().as_nanos()
}
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let src = std::fs::read_to_string(dir.join("src/main.rs")).unwrap();
    let all: Vec<_> = src
        .split_once("const RULES:")
        .unwrap()
        .1
        .split_once("];")
        .unwrap()
        .0
        .lines()
        .skip(1)
        .map(|s| s.trim().trim_end_matches(',').trim_matches('"'))
        .collect();
    assert_eq!(all.len(), 32);
    println!("data,case,mode,paths,hits,loops,round,order,globset_ns,fast_ns,direct_ns");
    for file in ["paths.txt", "held.txt"] {
        let text = std::fs::read_to_string(dir.join(file)).unwrap();
        let paths: Vec<_> = text.lines().collect();
        for (case, rules) in [
            ("suffix", &all[..1]),
            ("prefix", &["src/*"][..]),
            ("contains", &["*src/*"][..]),
            ("mixed8", &all[..8]),
            ("mixed32", &all[..]),
        ] {
            for literal in [false, true] {
                let mut b = GlobSetBuilder::new();
                for r in rules {
                    fast_glob::validate(r).unwrap();
                    b.add(
                        GlobBuilder::new(r)
                            .literal_separator(literal)
                            .build()
                            .unwrap(),
                    );
                }
                let set = b.build().unwrap();
                let set_fn = |s: &str, o: &mut Vec<usize>| {
                    if rules.len() == 1 {
                        o.clear();
                        if set.is_match(s) {
                            o.push(0)
                        }
                    } else {
                        set.matches_into(s, o)
                    }
                };
                let fast = |s: &str, o: &mut Vec<usize>| {
                    o.clear();
                    for (i, p) in rules.iter().enumerate() {
                        if fast_glob::glob_match(p, s) {
                            o.push(i)
                        }
                    }
                };
                let simple: fn(&str) -> bool = match case {
                    "suffix" => |s| s.ends_with(".rs"),
                    "prefix" => |s| s.starts_with("src/"),
                    "contains" => |s| s.contains("src/"),
                    _ => |_| unreachable!(),
                };
                let direct = |s: &str, o: &mut Vec<usize>| {
                    o.clear();
                    if simple(s) {
                        o.push(0)
                    }
                };
                let mut ids = vec![];
                let mut comp = vec![];
                let (mut mismatch, mut hits) = (0, 0);
                for &s in &paths {
                    set_fn(s, &mut ids);
                    hits += ids.len();
                    fast(s, &mut comp);
                    if ids != comp {
                        mismatch += 1;
                    }
                    if rules.len() == 1 && !literal {
                        direct(s, &mut comp);
                        assert_eq!(ids, comp, "{case} {s}");
                    }
                }
                let mode = if literal { "literal" } else { "default" };
                eprintln!(
                    "{file},{case},{mode},fast_mismatch={mismatch}/{},hits={hits}",
                    paths.len()
                );
                if hits == 0 {
                    continue;
                }
                let challenger = if literal {
                    if mismatch > 0 {
                        continue;
                    }
                    1
                } else {
                    if rules.len() != 1 {
                        continue;
                    }
                    2
                };
                let loops = (if rules.len() > 1 { 3000 } else { 40000 }) / paths.len() + 1;
                for round in 0..=20 {
                    let mut ns = [0u128; 3];
                    let mut order = [0, challenger];
                    if round % 2 == 1 {
                        order.reverse();
                    }
                    for i in order {
                        ns[i] = match i {
                            0 => time(set_fn, &paths, loops),
                            1 => time(fast, &paths, loops),
                            _ => time(direct, &paths, loops),
                        };
                    }
                    if round > 0 {
                        println!(
                            "{file},{case},{mode},{},{hits},{loops},{round},{}{},{}",
                            paths.len(),
                            order[0],
                            order[1],
                            ns.map(|n| if n == 0 { String::new() } else { n.to_string() })
                                .join(",")
                        );
                    }
                }
            }
        }
    }
}
