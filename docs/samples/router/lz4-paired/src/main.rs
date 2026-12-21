#![forbid(unsafe_code)]
use std::{hint::black_box, time::Instant};

fn decode(native: bool, input: &[u8], out: &mut [u8]) -> usize {
    if native {
        lz4::block::decompress_to_buffer(input, Some(out.len() as i32), out).unwrap()
    } else {
        lz4_flex::block::decompress_into(input, out).unwrap()
    }
}
fn main() {
    let reverse = std::env::args().nth(1).as_deref() == Some("reverse");
    let mut inputs: [(&str, &[u8]); 2] = [
        ("paths", include_bytes!("../../globs/paths.txt")),
        ("csv", include_bytes!("../../valid/confirm.csv")),
    ];
    if reverse {
        inputs.reverse()
    }
    println!("input,size,round,native_first,loops,lz4_ns,flex_ns");
    for (key, src) in inputs {
        for size in [128, 4096] {
            let blocks: Vec<_> = src
                .chunks(size)
                .map(|s| (lz4_flex::block::compress(s), s))
                .collect();
            let mut buf = vec![0; size];
            let loops = (1usize << 21).div_ceil(src.len());
            for round in 0..26 {
                let first = reverse ^ (round % 2 == 0);
                let mut t = [0; 2];
                for native in [first, !first] {
                    for (b, s) in &blocks {
                        buf.fill(0);
                        let out = &mut buf[..s.len()];
                        assert_eq!(decode(native, b, out), s.len());
                        assert_eq!(out, *s);
                    }
                    let start = Instant::now();
                    for _ in 0..loops {
                        for (b, s) in &blocks {
                            let out = &mut buf[..s.len()];
                            assert_eq!(decode(native, black_box(b), out), s.len());
                            black_box(out);
                        }
                    }
                    t[native as usize] = start.elapsed().as_nanos();
                }
                if round >= 2 {
                    println!(
                        "{key},{size},{},{first},{loops},{},{}",
                        round - 2,
                        t[1],
                        t[0]
                    );
                }
            }
        }
    }
}
