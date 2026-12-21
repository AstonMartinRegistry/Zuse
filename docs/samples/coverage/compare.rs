#![forbid(unsafe_code)]
use std::{fmt::Write, hint::black_box as bb, time::Instant};
fn test<T: PartialEq>(name: &str, a: impl Fn() -> T, b: impl Fn() -> T) {
    assert!(a() == b(), "output mismatch {name}");
    let rev = std::env::args().nth(1).unwrap() == "B";
    let measure = |alt: bool, n: usize| {
        let now = Instant::now();
        for _ in 0..n {
            drop(bb(if alt { b() } else { a() }));
        }
        now.elapsed().as_nanos()
    };
    let mut n = 1;
    while n < 1024 && measure(false, n) < 1_500_000 {
        n *= 2;
    }
    for j in 0..12 {
        let first = (j % 2 == 0) ^ rev;
        let x = measure(first, n);
        let y = measure(!first, n);
        let (stock, patch) = if first { (y, x) } else { (x, y) };
        println!("{name},{j},{n},{stock},{patch}");
    }
}
fn text() {
    macro_rules! paint {
        ($lib:ident,$mode:expr,$count:expr) => {{
            use $lib::{Color, Style};
            let mut s = String::with_capacity(65536);
            for i in 0..$count {
                let style = match bb($mode) {
                    0 => Style::new(),
                    1 => Color::Red.bold(),
                    _ => Color::Rgb(i as u8, 90, 145)
                        .on(Color::Fixed(141))
                        .bold()
                        .underline(),
                };
                write!(&mut s, "{}", style.paint(bb("WARN server timeout"))).unwrap();
            }
            s
        }};
    }
    for (m, label) in ["plain", "red", "rgb"].iter().enumerate() {
        test(
            &format!("ansi-{label}"),
            || paint!(stockansi, m, 900),
            || paint!(newansi, m, 900),
        );
    }
    for (kind, cases) in [
        (
            "ascii",
            ["eventHTTPCode", "tcpURLValue", "userName", "tcp_error_v3"],
        ),
        (
            "unicode",
            ["ΣυνολικόΣόμμα", "żółćÉtage", "東京2Δ", "İstanbulId"],
        ),
    ] {
        let words: Vec<_> = (0..640).map(|i| format!("{}{}", cases[i % 4], i)).collect();
        macro_rules! convert {
            ($lib:ident,$op:ident) => {{
                use $lib::*;
                bb(&words).iter().map(|w| w.$op()).collect::<Vec<_>>()
            }};
        }
        macro_rules! op {
            ($op:ident) => {
                test(
                    &format!("heck-{kind}-{}", stringify!($op)),
                    || convert!(stockheck, $op),
                    || convert!(newheck, $op),
                )
            };
        }
        op!(to_upper_camel_case);
        op!(to_lower_camel_case);
        op!(to_title_case);
        op!(to_kebab_case);
        op!(to_shouty_kebab_case);
        op!(to_snake_case);
        op!(to_shouty_snake_case);
        op!(to_train_case);
    }
}
fn unicode() {
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(stockbidi::bidi_class(c) as u8, newbidi::bidi_class(c) as u8);
    }
    for (label, line) in [
        (
            "ascii",
            "GET /orders?id=384 HTTP/1.1 200 OK, 2026-04-03 14:05:21",
        ),
        ("mixed", "Invoice رقم ١٣٤ for José — מחיר: 123.00 ₪ (東京)"),
        (
            "nonascii",
            "مرحبا بالعالم ۱۲۳۴ עברית العربية हिन्दी 東京 한글 가",
        ),
        (
            "marks",
            "Cafe\u{301} ① ﬁ ㍑ 가 가 Ｗｉｄｅ e\u{301}\u{323} ＡＢＣ",
        ),
    ] {
        let s = line.repeat(180);
        macro_rules! classes {
            ($lib:ident) => {
                bb(&s)
                    .chars()
                    .map(|c| $lib::bidi_class(c) as u8)
                    .collect::<Vec<_>>()
            };
        }
        macro_rules! layout {
            ($lib:ident) => {{
                let i = $lib::BidiInfo::new(bb(&s), None);
                i.reorder_line(&i.paragraphs[0], 0..s.len()).into_owned()
            }};
        }
        test(
            &format!("bidi-class-{label}"),
            || classes!(stockbidi),
            || classes!(newbidi),
        );
        test(
            &format!("bidi-layout-{label}"),
            || layout!(stockbidi),
            || layout!(newbidi),
        );
        macro_rules! norm {
            ($lib:ident,$op:ident) => {{
                use $lib::UnicodeNormalization;
                bb(&s).$op().collect::<String>()
            }};
        }
        macro_rules! op {
            ($op:ident) => {
                test(
                    &format!("norm-{label}-{}", stringify!($op)),
                    || norm!(stocknorm, $op),
                    || norm!(newnorm, $op),
                )
            };
        }
        op!(nfc);
        op!(nfd);
        op!(nfkc);
        op!(nfkd);
    }
}
fn codecs() {
    let mut x = 1873291u64;
    for (label, data) in [
        ("runs", vec![b'X'; 65536]),
        ("short", b"abcde-abcdf-abcdd-abcde-abcee-".repeat(2048)),
        (
            "json",
            (0..1200)
                .map(|i| {
                    format!(
                        r#"{{"index":{i},"name":"event-{}","user":"u{}"}}"#,
                        i % 12,
                        i % 121
                    )
                })
                .collect::<String>()
                .into_bytes(),
        ),
        (
            "noise",
            (0..65536)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    x as u8
                })
                .collect(),
        ),
    ] {
        for lvl in [1, 6] {
            let compressed = stockinflate::deflate::compress_to_vec(&data, lvl);
            assert_eq!(
                newinflate::inflate::decompress_to_vec(&compressed).unwrap(),
                data
            );
            test(
                &format!("inflate-{label}-{lvl}"),
                || stockinflate::inflate::decompress_to_vec(bb(&compressed)).unwrap(),
                || newinflate::inflate::decompress_to_vec(bb(&compressed)).unwrap(),
            );
            test(
                &format!("slim-{label}-{lvl}"),
                || stockslim::deflate::compress_to_vec(bb(&data), lvl),
                || newslim::deflate::compress_to_vec(bb(&data), lvl),
            );
            test(
                &format!("stream-{label}-{lvl}"),
                || stockstream::deflate::compress_to_vec(bb(&data), lvl),
                || newstream::deflate::compress_to_vec(bb(&data), lvl),
            );
        }
    }
}
fn glob() {
    for (label, pat) in [
        ("literal", "src/0/mod.rs"),
        ("extension", "src/*/*.rs"),
        ("nested", "src/**/mod*.rs"),
        ("star", "src/*"),
        ("miss", "*/src/*test*.rs"),
    ] {
        let paths: Vec<_> = (0..2560)
            .map(|i| {
                format!(
                    "src/{}/{}",
                    i % 140,
                    ["mod.rs", "lib.rs", "test.md", "子/extra/mod.rs", ".local"][i % 5]
                )
            })
            .collect();
        let a = stockglob::Pattern::new(pat).unwrap();
        let b = newglob::Pattern::new(pat).unwrap();
        let c = bothglob::Pattern::new(pat).unwrap();
        macro_rules! run {
            ($p:ident) => {
                bb(&paths).iter().map(|s| $p.matches(s)).collect::<Vec<_>>()
            };
        }
        test(&format!("glob-first-{label}"), || run!(a), || run!(b));
        test(&format!("glob-both-{label}"), || run!(a), || run!(c));
    }
    for (label, pat) in [
        ("rust", "walk/**/*.rs"),
        ("miss", "walk/**/missing*.json"),
        ("star", "walk/*/*"),
    ] {
        macro_rules! walk {
            ($lib:ident) => {
                $lib::glob(bb(pat))
                    .unwrap()
                    .map(|p| p.unwrap())
                    .collect::<Vec<_>>()
            };
        }
        test(
            &format!("walk-{label}"),
            || walk!(stockglob),
            || walk!(bothglob),
        );
    }
}
fn main() {
    if std::env::args().nth(1).unwrap() == "A" {
        text();
        unicode();
        codecs();
        glob()
    } else {
        glob();
        codecs();
        unicode();
        text()
    }
}
