use std::{hint::black_box, time::Instant};
fn time(f: impl Fn(&str) -> bool, paths: &[&str], loops: usize) -> u128 {
    let mut out = Vec::with_capacity(32);
    let t = Instant::now();
    for _ in 0..loops {
        for &p in black_box(paths) {
            out.clear();
            if f(black_box(p)) {
                out.push(0usize);
            }
            black_box(out.as_slice());
        }
    }
    t.elapsed().as_nanos()
}
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    println!("data,case,paths,hits,loops,round,first,zglob_ns,direct_ns");
    for file in ["paths.txt", "held.txt"] {
        let text = std::fs::read_to_string(dir.join(file)).unwrap();
        let paths: Vec<_> = text.lines().collect();
        for p in ["*.rs", "src/*", "*src/*"] {
            let pat = glob::Pattern::new(p).unwrap();
            let direct: fn(&str) -> bool = match p {
                "*.rs" => |s| s.ends_with(".rs"),
                "src/*" => |s| s.starts_with("src/"),
                _ => |s| s.contains("src/"),
            };
            let matcher = |s: &str| pat.matches(s);
            let mut hits = 0;
            for &s in &paths {
                assert_eq!(matcher(s), direct(s), "{p} {s}");
                hits += usize::from(direct(s));
            }
            if hits == 0 {
                continue;
            }
            let loops = 60000 / paths.len() + 1;
            for round in 0..=20 {
                let (a, b, first) = if round % 2 == 1 {
                    (
                        time(matcher, &paths, loops),
                        time(direct, &paths, loops),
                        "zglob",
                    )
                } else {
                    let b = time(direct, &paths, loops);
                    (time(matcher, &paths, loops), b, "direct")
                };
                if round > 0 {
                    println!(
                        "{file},{p},{},{hits},{loops},{round},{first},{a},{b}",
                        paths.len()
                    );
                }
            }
        }
    }
}
