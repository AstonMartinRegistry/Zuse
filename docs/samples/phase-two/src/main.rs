//! Independent controls outside the default dependency graph.
use image::{codecs::jpeg::JpegEncoder, ExtendedColorType, ImageFormat};
use std::{hint::black_box, time::Instant};
use zuse::zglob::{Glob, GlobSetBuilder, Pattern};
use zuse::zimage::jpeg_rgba;

fn compare<T: Eq>(
    label: &str,
    reps: usize,
    mut baseline: impl FnMut() -> T,
    mut candidate: impl FnMut() -> T,
) {
    assert!(baseline() == candidate(), "{label}");
    fn time<T>(reps: usize, f: &mut impl FnMut() -> T) -> u128 {
        let t = Instant::now();
        for _ in 0..reps {
            black_box(f());
        }
        t.elapsed().as_nanos()
    }
    for r in 0..24 {
        let (a, b) = if r % 2 == 0 {
            (time(reps, &mut baseline), time(reps, &mut candidate))
        } else {
            let b = time(reps, &mut candidate);
            (time(reps, &mut baseline), b)
        };
        println!("{label},{r},{reps},{a},{b}");
    }
}
fn paths() {
    for (name, data) in [
        ("repo", include_str!("../../router/globs/paths.txt")),
        ("held", include_str!("../../router/globs/held.txt")),
    ] {
        let paths: Vec<_> = data.lines().collect();
        for (kind, rule) in [
            ("suffix", "*.rs"),
            ("contains", "*src/*"),
            ("prefix", "src/*"),
            ("fallback", "*/src/*.rs"),
        ] {
            let a = glob::Pattern::new(rule).unwrap();
            let b = Pattern::new(rule).unwrap();
            for s in &paths {
                assert_eq!(a.matches(s), b.matches(s))
            }
            compare(
                &format!("glob-{name}-{kind}"),
                12000 / paths.len(),
                || paths.iter().filter(|s| a.matches(black_box(s))).count(),
                || paths.iter().filter(|s| b.matches(black_box(s))).count(),
            );
        }
        let suffix = Pattern::new("*.rs").unwrap();
        let contains = Pattern::new("*src/*").unwrap();
        let prefix = Pattern::new("src/*").unwrap();
        for &s in &paths {
            assert_eq!(suffix.matches(s), s.ends_with(".rs"));
            assert_eq!(contains.matches(s), s.contains("src/"));
            assert_eq!(prefix.matches(s), s.starts_with("src/"));
        }
        compare(
            &format!("std-{name}-suffix"),
            12000 / paths.len(),
            || {
                paths
                    .iter()
                    .filter(|s| black_box(s).ends_with(".rs"))
                    .count()
            },
            || {
                paths
                    .iter()
                    .filter(|s| suffix.matches(black_box(s)))
                    .count()
            },
        );
        compare(
            &format!("std-{name}-prefix"),
            12000 / paths.len(),
            || {
                paths
                    .iter()
                    .filter(|s| black_box(s).starts_with("src/"))
                    .count()
            },
            || {
                paths
                    .iter()
                    .filter(|s| prefix.matches(black_box(s)))
                    .count()
            },
        );
        compare(
            &format!("std-{name}-contains"),
            12000 / paths.len(),
            || {
                paths
                    .iter()
                    .filter(|s| black_box(s).contains("src/"))
                    .count()
            },
            || {
                paths
                    .iter()
                    .filter(|s| contains.matches(black_box(s)))
                    .count()
            },
        );
        let rules = [
            "*.rs",
            "*.md",
            "*.toml",
            "*.csv",
            "*.json",
            "*/src/*",
            "*/tests/*",
            "*README*",
        ];
        let a: Vec<_> = rules
            .iter()
            .map(|r| glob::Pattern::new(r).unwrap())
            .collect();
        let mut builder = GlobSetBuilder::new();
        for rule in rules {
            builder.add(Glob::new(rule).unwrap());
        }
        let b = builder.build().unwrap();
        let mut x = Vec::with_capacity(8);
        let mut y = Vec::with_capacity(8);
        let direct = |s: &str, out: &mut Vec<usize>| {
            out.clear();
            for (i, p) in a.iter().enumerate() {
                if p.matches(s) {
                    out.push(i);
                }
            }
        };
        for path in &paths {
            direct(path, &mut x);
            b.matches_into(path, &mut y);
            assert_eq!(x, y);
        }
        compare(
            &format!("glob-{name}-set8"),
            3000 / paths.len(),
            || {
                paths
                    .iter()
                    .map(|s| {
                        direct(black_box(s), &mut x);
                        black_box(&x).len()
                    })
                    .sum::<usize>()
            },
            || {
                paths
                    .iter()
                    .map(|s| {
                        b.matches_into(black_box(s), &mut y);
                        black_box(&y).len()
                    })
                    .sum::<usize>()
            },
        );
    }
}
fn images(mut seed: u64) {
    for (w, h, kind) in [
        (8, 8, "tiny"),
        (256, 193, "tiles"),
        (257, 193, "noise"),
        (257, 193, "gray"),
    ] {
        let (color, channels) = if kind == "gray" {
            (ExtendedColorType::L8, 1)
        } else {
            (ExtendedColorType::Rgb8, 3)
        };
        let mut bytes = Vec::new();
        let input = (0..w * h * channels)
            .map(|i| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                if kind == "tiles" {
                    ((i / (w * channels * 16) + i / channels / 16) * 47) as u8
                } else {
                    (seed >> 32) as u8
                }
            })
            .collect::<Vec<_>>();
        JpegEncoder::new_with_quality(&mut bytes, 85)
            .encode(&input, w as u32, h as u32, color)
            .unwrap();
        compare(
            &format!("jpeg-{kind}"),
            if w < 16 { 100 } else { 3 },
            || {
                let img = image::load_from_memory_with_format(black_box(&bytes), ImageFormat::Jpeg)
                    .unwrap()
                    .into_rgba8();
                (img.width() as usize, img.height() as usize, img.into_raw())
            },
            || {
                let img = jpeg_rgba(black_box(&bytes), w, h, w * h * 4).unwrap();
                (img.width, img.height, img.pixels)
            },
        );
    }
}
fn main() {
    println!("case,round,reps,control_ns,zuse_ns");
    paths();
    images(std::env::args().nth(1).unwrap().parse().unwrap());
}
