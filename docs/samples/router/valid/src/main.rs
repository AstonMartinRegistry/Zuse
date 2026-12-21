use std::{hint::black_box, time::Instant};
fn standard(x: &[u8]) -> bool {
    std::str::from_utf8(x).is_ok()
}
fn compat(x: &[u8]) -> bool {
    simdutf8::compat::from_utf8(x).is_ok()
}
fn basic(x: &[u8]) -> bool {
    simdutf8::basic::from_utf8(x).is_ok()
}
fn ascii(x: &[u8]) -> bool {
    x.is_ascii() || standard(x)
}
fn check(x: &[u8]) {
    let a = std::str::from_utf8(x);
    assert_eq!(a.is_ok(), smoothutf8::verify(x));
    assert_eq!(a.is_ok(), ascii(x));
    assert_eq!(a.is_ok(), basic(x));
    assert_eq!(
        a.map_err(|e| (e.valid_up_to(), e.error_len())),
        simdutf8::compat::from_utf8(x).map_err(|e| (e.valid_up_to(), e.error_len()))
    );
}
fn time(data: &[Vec<u8>], loops: usize, f: impl Fn(&[u8]) -> bool) -> u128 {
    let t = Instant::now();
    for _ in 0..loops {
        for x in black_box(data) {
            black_box(f(black_box(x)));
        }
    }
    t.elapsed().as_nanos()
}
fn bench(name: &str, data: Vec<Vec<u8>>) {
    for d in &data {
        check(d);
    }
    let valid = data.iter().filter(|x| standard(x)).count();
    let bytes: usize = data.iter().map(Vec::len).sum();
    let loops = (120000 / data.len()).min(4000000 / bytes).max(1);
    for r in 0..=20 {
        let mut ns = [0; 5];
        for j in [0usize, 1, 4, 2, 3] {
            let i = (r + if r % 10 < 5 { j } else { 4 - j }) % 5;
            ns[i] = match i {
                0 => time(&data, loops, standard),
                1 => time(&data, loops, compat),
                2 => time(&data, loops, basic),
                3 => time(&data, loops, smoothutf8::verify),
                _ => time(&data, loops, ascii),
            };
        }
        if r > 0 {
            println!(
                "{name},{},{bytes},{valid},{loops},{r},{},{},{},{},{}",
                data.len(),
                ns[0],
                ns[1],
                ns[2],
                ns[3],
                ns[4]
            );
        }
    }
}
fn main() {
    check(&[]);
    for i in 0..=u16::MAX {
        let d = i.to_le_bytes();
        check(&d);
        if i < 256 {
            check(&d[..1])
        }
    }
    for n in 0..=130 {
        for offset in 0..8 {
            for t in [
                "😀".as_bytes(),
                "é".as_bytes(),
                "界".as_bytes(),
                &[0xed, 0xa0, 0x80],
                &[0xf4, 0x90, 0x80, 0x80],
                &[0xc0, 0x80],
            ] {
                let mut buf = vec![b'x'; offset + n];
                buf.extend(t);
                buf.extend([b'y'; 16]);
                for len in 0..=t.len() + 16 {
                    check(&buf[offset..offset + n + len]);
                }
            }
        }
    }
    println!("name,fields,bytes,valid,loops,round,std_ns,compat_ns,basic_ns,smooth_ns,ascii_ns");
    let held = std::env::args().nth(1).unwrap() == "2";
    let phrase = if held {
        "한국어語éשלום🦀"
    } else {
        "汉字🌐भारतعربى"
    };
    let ascii_data = if held {
        "4729_718.member-x"
    } else {
        "test/key_id.00023"
    };
    for n in [4usize, 8, 16, 32, 64, 128, 1024, 4096] {
        let mut records = Vec::new();
        let mut mixed = Vec::new();
        for id in 0..256 {
            let mut d = ascii_data.repeat(1 + n / ascii_data.len()).into_bytes();
            d.truncate(n);
            d.rotate_left(id % n);
            records.push(d.clone());
            let mut u = phrase.repeat(1 + n / phrase.len());
            let mut k = n - id % (n / 4 + 1);
            while !u.is_char_boundary(k) {
                k -= 1;
            }
            u.truncate(k);
            d[..k].copy_from_slice(u.as_bytes());
            mixed.push(d);
        }
        bench(&format!("ascii{n}"), records.clone());
        bench(&format!("unicode{n}"), mixed.clone());
        for i in 0..records.len() {
            if i % 13 == 0 {
                records[i] = mixed[i].clone();
            }
            if i % 37 == 0 {
                records[i][i % n] = 0xff;
            }
        }
        bench(&format!("blend{n}"), records);
    }
    let text = std::fs::read_to_string(std::env::args().nth(2).unwrap()).unwrap();
    bench(
        "paths",
        text.lines().map(|s| s.as_bytes().to_vec()).collect(),
    );
    bench(
        "filenames",
        text.lines()
            .map(|s| s.split('/').next_back().unwrap().as_bytes().to_vec())
            .collect(),
    );
}
