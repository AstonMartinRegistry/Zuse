#![forbid(unsafe_code)]

#[cfg(feature = "ztext")]
#[test]
fn one_edit_matches_dynamic_programming() {
    use zuse::ztext::ByteMatcher;
    fn oracle(q: &[u8], s: &[u8]) -> bool {
        let mut prev: Vec<_> = (0..=q.len()).collect();
        let mut old = prev.clone();
        for i in 1..=s.len() {
            let mut next = vec![0; q.len() + 1];
            for j in 1..=q.len() {
                next[j] = (prev[j] + 1)
                    .min(next[j - 1] + 1)
                    .min(prev[j - 1] + usize::from(s[i - 1] != q[j - 1]));
                if i > 1 && j > 1 && s[i - 1] == q[j - 2] && s[i - 2] == q[j - 1] {
                    next[j] = next[j].min(old[j - 2] + 1)
                }
            }
            if next[q.len()] <= 1 {
                return true;
            }
            old = prev;
            prev = next;
        }
        false
    }
    fn binary(n: usize) -> Vec<u8> {
        (0..n.ilog2()).map(|i| ((n >> i) & 1) as u8).collect()
    }
    for x in 4..256 {
        let q = binary(x);
        let m = ByteMatcher::new(&q).unwrap();
        for y in 1..512 {
            let s = binary(y);
            assert_eq!(m.is_match(&s), oracle(&q, &s), "{q:?} {s:?}");
        }
    }
    for n in [0, 1, 65] {
        assert!(ByteMatcher::new(&vec![0; n]).is_none())
    }
    let q: Vec<u8> = (192..=255).collect();
    let m = ByteMatcher::new(&q).unwrap();
    for i in 0..64 {
        let mut s = q.clone();
        s.remove(i);
        assert!(m.is_match(&s));
        let mut s = q.clone();
        s.insert(i, 10);
        assert!(m.is_match(&s));
        let mut s = q.clone();
        s[i] = 0;
        assert!(m.is_match(&s));
        if i < 63 {
            s = q.clone();
            s.swap(i, i + 1);
            assert!(m.is_match(&s))
        }
    }
    assert!(!m.is_match(&[0; 64]));
}

#[cfg(feature = "ztext")]
#[test]
fn strict_decimals() {
    use zuse::ztext::parse_fixed;
    for i in 0..=50_000u64 {
        assert_eq!(
            parse_fixed::<2>(format!("{}.{:02}", i / 100, i % 100).as_bytes()),
            Some(i)
        );
    }
    for s in [
        "",
        "1",
        "1.",
        ".22",
        "1.2",
        "1.222",
        "+1.22",
        "-1.22",
        "1e02",
        "0.00 ",
        "1.00,x",
        "雪.00",
        "184467440737095516.16",
    ] {
        assert_eq!(parse_fixed::<2>(s.as_bytes()), None);
    }
    assert_eq!(parse_fixed::<2>(b"184467440737095516.15"), Some(u64::MAX));
    assert_eq!(parse_fixed::<0>(b"007"), Some(7));
    assert_eq!(parse_fixed::<{ usize::MAX }>(b"1"), None);
}

#[cfg(feature = "zstats")]
#[test]
fn percentiles_match_sorted_inputs() {
    use zuse::zstats::percentiles;
    assert_eq!(percentiles(&[], &[]), Some(vec![]));
    assert_eq!(percentiles(&[], &[1]), None);
    assert_eq!(percentiles(&[1], &[101]), None);
    for n in [1, 2, 99, 100, 101, 4096, 4097, 24576] {
        for mask in [0, 4095, 65535, u32::MAX] {
            let v: Vec<_> = (0..n)
                .map(|i| (i as u32).wrapping_mul(2654435761) & mask)
                .collect();
            let mut sorted = v.clone();
            sorted.sort_unstable();
            for ps in [vec![99], vec![99, 0, 50, 95, 95, 100], (0..=100).collect()] {
                let want: Vec<_> = ps
                    .iter()
                    .map(|&p| sorted[((n * p as usize).max(1) - 1) / 100])
                    .collect();
                assert_eq!(percentiles(&v, &ps), Some(want));
            }
        }
    }
}

#[cfg(feature = "ztoken")]
#[test]
fn wordpiece_offsets_and_rollback() {
    use zuse::ztoken::{VocabularyError, WordPiece};
    let vocab = [("a", 1), ("ab", 2), ("##b", 3), ("##雪", 4), ("🌲", 5)];
    let t = WordPiece::new(vocab, 0, 6).unwrap();
    let mut out = Vec::new();
    let text = "  abb\u{c}ab雪\u{2003}🌲\tab? a abb雪b";
    t.encode_into(text, &mut out);
    let pieces: Vec<_> = out.iter().map(|p| (p.id, &text[p.bytes.clone()])).collect();
    assert_eq!(
        pieces,
        [
            (2, "ab"),
            (3, "b"),
            (2, "ab"),
            (4, "雪"),
            (5, "🌲"),
            (0, "ab?"),
            (1, "a"),
            (0, "abb雪b")
        ]
    );
    t.encode_into("  ", &mut out);
    assert!(out.is_empty());
    for key in ["", "##", "aa bb"] {
        assert!(WordPiece::new([(key, 0)], 0, 1).is_err())
    }
    assert!(matches!(
        WordPiece::new([("x", 1), ("x", 2)], 0, 1),
        Err(VocabularyError::Duplicate)
    ));
    assert!(WordPiece::new(vocab, 0, 0).is_err());
}

#[cfg(feature = "zcompute")]
#[test]
fn fused_edge_tiles() {
    use zuse::zcompute::square_f64;
    for n in 0..=35 {
        let a: Vec<_> = (0..n * n).map(|i| i as f64 / 13.0 - 17.).collect();
        let b: Vec<_> = a.iter().copied().rev().collect();
        let mut out = vec![f64::NAN; n * n];
        assert!(square_f64(n, &a, &b, &mut out));
        for i in 0..n {
            for j in 0..n {
                let expected = (0..n).fold(0.0, |acc, k| a[i * n + k].mul_add(b[k * n + j], acc));
                assert_eq!(out[i * n + j].to_bits(), expected.to_bits());
            }
        }
    }
    let mut out = [4.0];
    assert!(!square_f64(usize::MAX, &[], &[], &mut out));
    assert!(!square_f64(1, &[], &[1.0], &mut out));
    assert_eq!(out, [4.0]);
}
#[cfg(feature = "zmap")]
#[test]
fn repeated_and_unique() {
    use std::collections::HashMap;
    let mut owned = HashMap::<String, usize>::new();
    let mut borrowed = HashMap::new();
    let keys: Vec<_> = (0..2500)
        .map(|i| {
            if i < 1200 {
                "雪".to_string()
            } else {
                i.to_string()
            }
        })
        .collect();
    let items = keys.iter().map(|k| (k.as_str(), 1usize));
    zuse::zmap::aggregate(&mut owned, items.clone(), |n| n, |v, n| *v += n);
    zuse::zmap::aggregate_borrowed(&mut borrowed, items, |n| n, |v, n| *v += n);
    assert_eq!(owned["雪"], 1200);
    assert_eq!(owned.len(), 1301);
    assert!(borrowed.iter().all(|(k, v)| owned[*k] == *v));
}
#[cfg(feature = "zsystem")]
#[test]
fn bounded_retention() {
    let mut buf = zuse::zsystem::ResponseBuffer::new(64);
    assert_eq!(buf.write(|b| b.extend([5; 256])), [5; 256]);
    buf.write(|b| {
        assert_eq!(b.capacity(), 0);
        b.push(9);
    });
    buf.write(|b| assert!(b.capacity() > 0 && b.is_empty()));
}
#[cfg(feature = "zlz4")]
#[test]
fn raw_blocks() {
    use zuse::zcompress::lz4;
    let raw = b"abc".repeat(8192);
    let compressed = lz4::compress(&raw);
    let mut out = vec![0; raw.len()];
    assert_eq!(
        lz4::decompress_into(&compressed, &mut out).unwrap(),
        raw.len()
    );
    assert_eq!(out, raw);
    assert!(lz4::decompress_into(&compressed, &mut [0; 3]).is_err());
}
#[cfg(feature = "zbase64")]
#[test]
fn padded_encoding() {
    use zuse::zcompress::base64::STANDARD;
    assert_eq!(STANDARD.encode_to_string(b"zuse"), "enVzZQ==");
    assert_eq!(STANDARD.decode_to_vec("enVzZQ==").unwrap(), b"zuse");
    assert!(STANDARD.decode_to_vec("!!!!").is_err());
}

#[cfg(feature = "zmap")]
#[test]
fn aggregate_overflow_and_boundaries() {
    use zuse::zmap::sum_by_key;
    for n in [1usize, 511, 512, 513, 4096] {
        let vals = std::iter::repeat_n(("abc", 1u64), n);
        assert_eq!(sum_by_key(vals.clone()).unwrap()["abc"], n as u64);
        assert!(sum_by_key(vals.chain([("abc", u64::MAX)])).is_none());
    }
    assert!(sum_by_key([("x", u64::MAX), ("x", 1)].into_iter().filter(|_| true)).is_none());
}

#[cfg(feature = "zutf8")]
#[test]
fn utf8_boundaries() {
    fn check(input: &[u8]) {
        let reference = std::str::from_utf8(input);
        assert_eq!(reference.is_ok(), zuse::zutf8::verify(input));
        assert_eq!(
            reference.map_err(|e| (e.valid_up_to(), e.error_len())),
            zuse::zutf8::from_utf8(input).map_err(|e| (e.valid_up_to(), e.error_len()))
        );
    }
    for i in 0..=u16::MAX {
        check(&i.to_be_bytes())
    }
    for n in 0..=130 {
        let mut buf = vec![b'a'; n];
        buf.extend_from_slice("🌲雪".as_bytes());
        for k in n..=buf.len() {
            check(&buf[..k])
        }
        for k in 0..buf.len() {
            let saved = buf[k];
            buf[k] = 0xff;
            check(&buf);
            buf[k] = saved;
        }
    }
}

#[cfg(feature = "ztoken")]
#[test]
fn greedy_trie_matches_independent_prefix_scan() {
    use zuse::ztoken::{Piece, WordPiece};
    let vocab = [
        ("a", 1),
        ("b", 2),
        ("ab", 3),
        ("ba", 4),
        ("##a", 5),
        ("##ab", 6),
        ("##bb", 7),
    ];
    let trie = WordPiece::new(vocab, 0, 12).unwrap();
    let mut out = Vec::new();
    for code in 2usize..8192 {
        let word: String = (0..code.ilog2())
            .map(|i| if code & (1 << i) == 0 { 'a' } else { 'b' })
            .collect();
        let mut expected = Vec::new();
        let mut pos = 0;
        while pos < word.len() {
            let best = vocab
                .iter()
                .filter_map(|&(token, id)| {
                    if token.starts_with("##") != (pos != 0) {
                        return None;
                    }
                    let t = token.trim_start_matches("##");
                    word[pos..].starts_with(t).then_some((t.len(), id))
                })
                .max();
            if let Some((n, id)) = best {
                expected.push(Piece {
                    id,
                    bytes: pos..pos + n,
                });
                pos += n;
            } else {
                expected = vec![Piece {
                    id: 0,
                    bytes: 0..word.len(),
                }];
                break;
            }
        }
        trie.encode_into(&word, &mut out);
        assert_eq!(out, expected, "{word}");
    }
}

#[cfg(feature = "zmap")]
#[test]
fn detect_changes_in_key_distribution() {
    use std::collections::HashMap;
    let keys: Vec<_> = (0..4900)
        .map(|i| format!("k{}", if (i / 550) % 2 == 0 { i } else { i % 5 }))
        .collect();
    let items = keys.iter().enumerate().map(|(i, k)| (k.as_str(), i as u64));
    let mut oracle = HashMap::<String, u64>::new();
    for (k, v) in items.clone() {
        *oracle.entry(k.to_owned()).or_default() += v
    }
    assert_eq!(zuse::zmap::sum_by_key(items).unwrap(), oracle);
    assert!(zuse::zmap::sum_by_key((0..1000).map(|i| if i == 87 {
        ("x", u64::MAX)
    } else {
        ("x", 1)
    }))
    .is_none());
}
