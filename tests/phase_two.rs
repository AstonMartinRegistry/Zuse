#![forbid(unsafe_code)]

#[cfg(feature = "zstats")]
#[test]
fn combined_matches_full_order() {
    use zuse::zstats::percentiles_with_top as run;
    assert_eq!(run(&[], &[0], 10), None);
    assert_eq!(run(&[], &[], usize::MAX), Some((vec![], vec![])));
    for n in [
        1, 2, 32, 63, 64, 65, 255, 256, 257, 511, 512, 513, 4096, 4097, 24576, 65538,
    ] {
        for mask in [0u32, 1, 15, 4095, 65535, 65536, u32::MAX] {
            let mut v: Vec<_> = (0..n)
                .map(|i| u32::MAX - ((i as u32).wrapping_mul(2654435761) & mask))
                .collect();
            for mode in 0..3 {
                if mode == 1 {
                    v.sort_unstable()
                } else if mode == 2 {
                    v.reverse()
                }
                let mut ids: Vec<_> = (0..n).collect();
                ids.sort_by_key(|&i| std::cmp::Reverse(v[i]));
                let mut ps: Vec<u8> = (0..=100).rev().collect();
                ps.extend([0, 95, 95, 50]);
                let qs: Vec<_> = ps
                    .iter()
                    .map(|&p| v[ids[n - 1 - (n * p as usize).saturating_sub(1) / 100]])
                    .collect();
                for k in [0, 1, 10, n / 2, n, usize::MAX] {
                    let (q, top) = run(&v, &ps, k).unwrap();
                    assert_eq!(q, qs);
                    assert_eq!(top, ids[..k.min(n)]);
                }
                for short in [[0, 50, 95, 99], [1, 1, 1, 100], [50, 95, 95, 95]] {
                    for k in [1, 10, 16, 17] {
                        let (got, top) = run(&v, &short, k).unwrap();
                        let expected =
                            short.map(|p| v[ids[n - 1 - (n * p as usize).saturating_sub(1) / 100]]);
                        assert_eq!(got, expected);
                        assert_eq!(top, ids[..k.min(n)]);
                    }
                }
                assert_eq!(run(&v, &[101], 1), None);
                assert_eq!(run(&v, &[], 1).unwrap().1, ids[..1]);
            }
        }
    }
}

#[cfg(feature = "zglob")]
#[test]
fn compare_globs() {
    use zuse::zglob::Pattern;
    let parts = [
        "", "a", "A", "é", "雪", "🌲", "a/b", ".", "/", "\\", "?", "**", "*", "[x]", "[!a]", "[",
        "*a?",
    ];
    for a in parts {
        for b in parts {
            for c in ["", "*", "/", "a"] {
                let pattern = format!("{a}{b}{c}");
                let reference = glob::Pattern::new(&pattern);
                let candidate = Pattern::new(&pattern);
                assert_eq!(candidate.is_ok(), reference.is_ok(), "{pattern}");
                if let (Ok(f), Ok(g)) = (candidate, reference) {
                    for s in parts
                        .iter()
                        .chain([".git/foo", "src/main.rs", "a/b/c", "\0a", "/雪/"].iter())
                    {
                        assert_eq!(f.matches(s), g.matches(s), "{pattern} {s}");
                    }
                }
            }
        }
    }
}

#[cfg(feature = "zimage")]
#[test]
fn compare_pixels() {
    use zuse::zimage::jpeg_rgba;
    for (input, expected) in [
        (
            include_bytes!("fixtures/rgb.jpg").as_slice(),
            include_bytes!("fixtures/rgb.rgba"),
        ),
        (
            include_bytes!("fixtures/gray.jpg").as_slice(),
            include_bytes!("fixtures/gray.rgba"),
        ),
    ] {
        let frame = jpeg_rgba(input, 17, 13, 884).unwrap();
        assert_eq!((frame.width, frame.height), (17, 13));
        assert_eq!(frame.pixels.as_slice(), expected);
        assert!(jpeg_rgba(input, 17, 13, 883).is_none());
        assert!(jpeg_rgba(input, 16, 13, 884).is_none());
        assert!(jpeg_rgba(input, 17, 12, 884).is_none());
        for n in [0, 1, 2, 8, 32, 64] {
            assert!(jpeg_rgba(&input[..n], 17, 13, 884).is_none())
        }
    }
    assert!(jpeg_rgba(b"invalid", 8, 8, 1024).is_none());
}

#[cfg(feature = "zglob-set")]
#[test]
fn rule_ids_and_semantic_boundaries() {
    use zuse::zglob::{Glob, GlobSetBuilder, Pattern};
    let mut builder = GlobSetBuilder::new();
    for pattern in ["*.rs", "*src/*", "*.{md,rs}", "?.rs", "*.rs"] {
        builder.add(Glob::new(pattern).unwrap());
    }
    let set = builder.build().unwrap();
    let mut ids = vec![99];
    set.matches_into("src/path.rs", &mut ids);
    assert_eq!(ids, [0, 1, 2, 4]);
    set.matches_into("雪.rs", &mut ids);
    assert_eq!(ids, [0, 2, 4]);
    assert!(Pattern::new("?.rs").unwrap().matches("雪.rs"));
    assert!(!Pattern::new("*.{md,rs}").unwrap().matches("雪.rs"));
}
