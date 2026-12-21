#![forbid(unsafe_code)]
#[path = "../../../../../src/utf8_candidate.rs"]
mod candidate;
use std::{hint::black_box, time::Instant};

fn standard(b: &[u8]) -> bool {
    std::str::from_utf8(b).is_ok()
}
fn guard(b: &[u8]) -> bool {
    b.is_ascii() || standard(b)
}
fn basic(b: &[u8]) -> bool {
    simdutf8::basic::from_utf8(b).is_ok()
}
fn compat(b: &[u8]) -> bool {
    simdutf8::compat::from_utf8(b).is_ok()
}
fn ps_basic(b: &[u8]) -> bool {
    ps::basic::from_utf8(b).is_ok()
}
fn ps_compat(b: &[u8]) -> bool {
    ps::compat::from_utf8(b).is_ok()
}
const METHODS: [fn(&[u8]) -> bool; 10] = [
    standard,
    guard,
    basic,
    compat,
    smoothutf8::verify,
    ps_basic,
    ps_compat,
    tpt_simd_text::is_valid_utf8,
    candidate::guarded,
    candidate::verify_field,
];
fn bench(case: &str, fields: Vec<Vec<u8>>, seed: usize, check_only: bool) {
    assert!(!fields.is_empty());
    for field in &fields {
        for (j, f) in METHODS.iter().enumerate() {
            assert_eq!(standard(field), f(field), "{case} {j}");
        }
    }
    if check_only {
        return;
    }
    let bytes = fields.iter().map(Vec::len).sum::<usize>();
    let loops = if fields.len() == 1 {
        2048
    } else {
        (524288 / bytes.max(1)).clamp(1, 384)
    };
    let valid = fields.iter().filter(|b| standard(b)).count();
    let m = METHODS.len();
    for round in 0..=2 * m {
        let mut times = [0u128; METHODS.len()];
        for slot in 0..m {
            let j = (seed % m + round + if round <= m { slot } else { m - 1 - slot }) % m;
            let method = METHODS[j];
            let mut count = 0usize;
            let t = Instant::now();
            for _ in 0..loops {
                for field in &fields {
                    count += black_box(method(black_box(field.as_slice()))) as usize;
                }
            }
            times[j] = t.elapsed().as_nanos();
            assert_eq!(count, valid * loops);
        }
        if round > 0 {
            print!(
                "{seed},{case},{},{bytes},{valid},{loops},{round}",
                fields.len()
            );
            for ns in times {
                print!(",{ns}");
            }
            println!();
        }
    }
}
fn main() {
    let seed = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let check_only = std::env::args().nth(2).as_deref() == Some("--check");
    let source = if seed % 2 == 0 {
        include_str!("../../../router/globs/paths.txt")
    } else {
        include_str!("../../../router/globs/held.txt")
    };
    let run = |name: &str, fields| bench(name, fields, seed, check_only);
    println!("seed,case,fields,bytes,valid,loops,round,std_ns,guard_ns,simd_basic_ns,simd_compat_ns,smooth_ns,ps_basic_ns,ps_compat_ns,tpt_ns,guarded_ns,zuse_ns");
    run(
        "paths",
        source.lines().map(|s| s.as_bytes().to_vec()).collect(),
    );
    run(
        "names",
        source
            .lines()
            .map(|s| s.rsplit('/').next().unwrap().as_bytes().to_vec())
            .collect(),
    );
    run("warm_file", vec![source.as_bytes().to_vec()]);
    for n in [7usize, 8, 15, 16, 17, 24, 31, 32, 48, 64, 128, 4096] {
        let mut ascii = Vec::new();
        let mut unicode = Vec::new();
        let mut blend = Vec::new();
        for i in 0..256 {
            let mut b = "test/member-003.".repeat(n / 16 + 1).into_bytes();
            b.truncate(n);
            b.rotate_left((seed + i) % n);
            let phrase = if seed % 2 == 0 {
                "한국어語éשלום🦀"
            } else {
                "汉字🌐भारतعربى"
            };
            let s = phrase.repeat(n / phrase.len() + 1);
            let mut k = n - i % (n / 4 + 1);
            while !s.is_char_boundary(k) {
                k -= 1
            }
            let mut u = b.clone();
            u[..k].copy_from_slice(&s.as_bytes()[..k]);
            let mut mixed = if i % 13 == 0 { u.clone() } else { b.clone() };
            if i % 37 == 0 {
                mixed[i % n] = 0xff
            }
            ascii.push(b);
            unicode.push(u);
            blend.push(mixed);
        }
        run(&format!("ascii{n}"), ascii);
        run(&format!("unicode{n}"), unicode);
        run(&format!("blend{n}"), blend);
    }
    // Length, character boundaries and corruption positions vary within
    // each batch. Keep the two sets of languages disjoint between seeds.
    let phrases = if seed % 2 == 0 {
        [
            "โปรไฟล์",
            "日本語の名前",
            "São Paulo",
            "Αθήνα",
            "中文繁體",
            "👩‍🚀",
        ]
    } else {
        [
            "Москва",
            "மதுரை",
            "안녕하세요",
            "القاهرة",
            "Tiếng Việt",
            "🇫🇷",
        ]
    };
    let mut state = (seed as u64) ^ 0x3a48_13f3_cfe1_d7b1;
    let mut next = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state as usize) % n
    };
    let mut ascii = Vec::new();
    let mut multilingual = Vec::new();
    let mut blend = Vec::new();
    let mut crossing = Vec::new();
    for _ in 0..4096 {
        let n = 8 + next(25);
        let a = (0..n).map(|_| b'!' + next(94) as u8).collect::<Vec<_>>();
        let mut u = a.clone();
        let phrase = phrases[next(phrases.len())];
        let mut k = phrase.len().min(n);
        while !phrase.is_char_boundary(k) {
            k -= 1;
        }
        let start = next(n - k + 1);
        u[start..start + k].copy_from_slice(&phrase.as_bytes()[..k]);
        let mut mixed = if next(5) == 0 { u.clone() } else { a.clone() };
        if next(100) == 0 {
            mixed[next(n)] = 0xff;
        }
        ascii.push(a);
        multilingual.push(u);
        blend.push(mixed);
        let len = 30 + next(70);
        let mut other = vec![b'.'; len];
        let pos = next(len - phrase.len() + 1);
        other[pos..pos + phrase.len()].copy_from_slice(phrase.as_bytes());
        if next(4) == 0 {
            other[next(len)] = 0x80 + next(128) as u8;
        }
        crossing.push(other);
    }
    run("variable_ascii", ascii);
    run("variable_languages", multilingual);
    run("variable_blend", blend);
    run("variable_boundaries", crossing);
    for (case, i) in [
        ("invalid_start", 0),
        ("invalid_center", 32768),
        ("invalid_end", 65535),
    ] {
        let mut buf = vec![b'a'; 65536];
        buf[i] = 0xff;
        run(case, vec![buf]);
    }
}
