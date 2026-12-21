use glob::Pattern;
use globset::{Glob, GlobSetBuilder};
use std::{hint::black_box, time::Instant};
const RULES: [&str; 32] = [
    "*.rs",
    "*.md",
    "*.toml",
    "*.csv",
    "*.json",
    "*/src/*",
    "*/tests/*",
    "*README*",
    "*Cargo*",
    "*lib.rs",
    "*.txt",
    "*test*",
    "*/benches/*",
    "*LICENSE*",
    "*docs/*",
    "*src/*.rs",
    "*/mod.rs",
    "*build*",
    "*.svg",
    "*data*",
    "*.lock",
    "*bench*",
    "*README.md",
    "*.py",
    "*.sh",
    "*.tsv",
    "*.yml",
    "*sample*",
    "*examples/*",
    "*.png",
    "*parser*",
    "*main.rs",
];
fn main() {
    for (p, s) in [
        ("?.rs", "é.rs"),
        ("*.{rs,md}", "a.md"),
        ("src/*", "src/nested/a.rs"),
        ("*.rs", ".hidden.rs"),
        ("*.rs", "a.RS"),
    ] {
        let a = Pattern::new(p).unwrap().matches(s);
        let b = Glob::new(p).unwrap().compile_matcher().is_match(s);
        eprintln!(
            "{} pattern={p} path={s} glob={a} globset={b}",
            if a == b { "agree" } else { "MISMATCH" }
        );
    }
    println!("dataset,case,n_rules,paths,hits,matched_paths,loops,round,first,glob_ns,globset_ns");
    for (data, text) in [
        ("release", include_str!("../paths.txt")),
        ("held", include_str!("../held.txt")),
    ] {
        let paths: Vec<_> = text.lines().collect();
        for (case, rules) in [
            ("suffix", &RULES[..1]),
            ("prefix", &["src/*"][..]),
            ("contains", &["*src/*"][..]),
            ("mixed8", &RULES[..8]),
            ("mixed32", &RULES[..]),
        ] {
            let patterns: Vec<_> = rules.iter().map(|r| Pattern::new(r).unwrap()).collect();
            let mut builder = GlobSetBuilder::new();
            for r in rules {
                builder.add(Glob::new(r).unwrap());
            }
            let set = builder.build().unwrap();
            let glob_fn = |s: &str, out: &mut Vec<usize>| {
                out.clear();
                for (id, p) in patterns.iter().enumerate() {
                    if p.matches(s) {
                        out.push(id)
                    }
                }
            };
            let set_fn = |s: &str, out: &mut Vec<usize>| {
                if rules.len() == 1 {
                    out.clear();
                    if set.is_match(s) {
                        out.push(0)
                    }
                } else {
                    set.matches_into(s, out)
                }
            };
            let mut a = Vec::with_capacity(rules.len());
            let mut b = Vec::with_capacity(rules.len());
            let (mut hits, mut matched) = (0, 0);
            for &path in &paths {
                glob_fn(path, &mut a);
                set_fn(path, &mut b);
                assert_eq!(a, b, "MISMATCH {case} {path}");
                hits += a.len();
                matched += usize::from(!a.is_empty());
            }
            let loops = if rules.len() == 1 { 24000 } else { 3000 } / paths.len() + 1;
            fn time(
                f: impl Fn(&str, &mut Vec<usize>),
                paths: &[&str],
                out: &mut Vec<usize>,
                loops: usize,
            ) -> u128 {
                let start = Instant::now();
                for _ in 0..loops {
                    for &p in black_box(paths) {
                        f(black_box(p), out);
                        black_box(out.as_slice());
                    }
                }
                start.elapsed().as_nanos()
            }
            for round in 0..=20 {
                let (ta, tb, first) = if round % 2 == 0 {
                    let ta = time(glob_fn, &paths, &mut a, loops);
                    (ta, time(set_fn, &paths, &mut b, loops), "glob")
                } else {
                    let tb = time(set_fn, &paths, &mut b, loops);
                    (time(glob_fn, &paths, &mut a, loops), tb, "globset")
                };
                if round > 0 {
                    println!(
                        "{data},{case},{},{},{hits},{matched},{loops},{round},{first},{ta},{tb}",
                        rules.len(),
                        paths.len()
                    );
                }
            }
        }
    }
}
