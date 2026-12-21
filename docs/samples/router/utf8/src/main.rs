use simdutf8::{basic, compat};
use std::{hint::black_box, time::Instant};

fn verify(b: &[u8]) {
    let a = std::str::from_utf8(b);
    assert_eq!(
        a.map_err(|e| (e.valid_up_to(), e.error_len())),
        compat::from_utf8(b).map_err(|e| (e.valid_up_to(), e.error_len()))
    );
    assert_eq!(a.ok(), basic::from_utf8(b).ok());
}
fn measure(name: &str, b: &[u8], seed: usize) {
    verify(b);
    let n = 524288 / b.len();
    for round in 0..19 {
        let mut ns = [0; 3];
        for k in [
            [0, 1, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
            [0, 2, 1],
            [1, 0, 2],
        ][(round + seed) % 6]
        {
            let start = Instant::now();
            macro_rules! run {
                ($f:path) => {
                    for _ in 0..n {
                        let _ = black_box($f(black_box(b)));
                    }
                };
            }
            match k {
                0 => run!(std::str::from_utf8),
                1 => run!(compat::from_utf8),
                _ => run!(basic::from_utf8),
            }
            ns[k] = start.elapsed().as_nanos();
        }
        if round > 0 {
            println!(
                "{name},{},{round},{n},{},{},{}",
                b.len(),
                ns[0],
                ns[1],
                ns[2]
            );
        }
    }
}
fn main() {
    let seed: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    for v in 0..=u16::MAX {
        verify(&v.to_le_bytes());
    }
    for i in 0..=132 {
        let mut v = vec![b'a'; i];
        verify(&v);
        for b in "🔬水ß".bytes() {
            v.push(b);
            verify(&v);
        }
        v.push(0xff);
        verify(&v);
    }
    let phrases = if seed == 1 {
        [
            "product id 481 price USD ",
            "商品编号 481 价格 🔬 € ",
            "line of text with occasional non ASCII in café. ",
        ]
    } else {
        [
            "next request queued ",
            "البيانات 東京 😃 예시 ",
            "Order to ship tomorrow from Zürich with tracking. ",
        ]
    };
    println!("case,bytes,round,iterations,std_ns,compat_ns,basic_ns");
    let root = std::env::args().nth(2).expect("Zuse checkout path");
    for file in [
        "ztoken/LANGUAGES.md",
        "docs/samples/coverage/compare.rs",
        "docs/samples/pointers/plan-forward.txt",
    ] {
        let bytes = std::fs::read(std::path::Path::new(&root).join(file)).unwrap();
        assert!(!bytes.is_empty() && bytes.len() <= 524288);
        measure(file, &bytes, seed);
    }
    for size in [32usize, 4096, 65536] {
        for (label, phrase) in ["ascii", "mixed", "sparse"].into_iter().zip(phrases) {
            let mut v = phrase.repeat(size.div_ceil(phrase.len()));
            let mut end = size;
            while !v.is_char_boundary(end) {
                end -= 1;
            }
            v.truncate(end);
            let mut v = v.into_bytes();
            v.resize(size, b' ');
            measure(label, &v, seed);
            if label == "mixed" && size == 65536 {
                v[size - 1] = 0xff;
                measure("last-invalid", &v, seed);
                v[0] = 0xff;
                measure("first-invalid", &v, seed);
            }
        }
    }
}
