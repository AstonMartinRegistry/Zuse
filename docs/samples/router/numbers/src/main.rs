#![forbid(unsafe_code)]
use lexical_write_integer::ToLexical;
use std::{fmt::Write, fs, hint::black_box, time::Instant};
macro_rules! test_width {
    ($name:ident,$ty:ty) => {
        fn $name(kind: &str, values: &[$ty]) {
            let reference = values.iter().map(|v| format!("{v}\n")).collect::<String>();
            let mut out = String::with_capacity(reference.len());
            let orders = [[0, 1, 3, 2], [1, 2, 0, 3], [2, 3, 1, 0], [3, 0, 2, 1]];
            for round in 0..28 {
                let mut times = [0; 4];
                for method in orders[round % 4] {
                    out.clear();
                    let input = black_box(values);
                    let start = Instant::now();
                    match method {
                        0 => {
                            for v in input {
                                write!(&mut out, "{v}\n").unwrap()
                            }
                        }
                        1 => {
                            for v in input {
                                out.push_str(&v.to_string());
                                out.push('\n');
                            }
                        }
                        2 => {
                            let mut buf = itoa::Buffer::new();
                            for &v in input {
                                out.push_str(buf.format(v));
                                out.push('\n');
                            }
                        }
                        3 => {
                            let mut buf = [0u8; 64];
                            for &v in input {
                                out.push_str(std::str::from_utf8(v.to_lexical(&mut buf)).unwrap());
                                out.push('\n');
                            }
                        }
                        _ => unreachable!(),
                    }
                    black_box(&out);
                    times[method] = start.elapsed().as_nanos();
                    assert_eq!(out, reference);
                }
                if round >= 4 {
                    println!(
                        "{kind},{},{},{},{},{},{},{},{},{}",
                        stringify!($ty),
                        values.len(),
                        reference.len(),
                        round,
                        round % 4,
                        times[0],
                        times[1],
                        times[2],
                        times[3]
                    );
                }
            }
        }
    };
}
test_width!(test32, u32);
test_width!(test64, u64);
fn main() {
    let mut args = std::env::args().skip(1);
    let mut files = fs::read_dir(args.next().unwrap())
        .unwrap()
        .map(|v| v.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "csv"))
        .collect::<Vec<_>>();
    files.sort();
    let suffix = args.next().unwrap();
    assert!(matches!(suffix.as_str(), "forward" | "reverse"));
    files.retain(|p| p.to_string_lossy().ends_with(&format!("-{suffix}.csv")));
    assert_eq!(files.len(), 12);
    let mut cols = [vec![], vec![]];
    for p in files {
        for line in fs::read_to_string(p).unwrap().lines() {
            let fields: Vec<_> = line.split(',').collect();
            assert_eq!(fields.len(), 4);
            for i in 0..2 {
                cols[i].push(fields[i + 2].parse::<u32>().unwrap())
            }
        }
    }
    println!("column,width,values,bytes,round,order,write_ns,to_string_ns,itoa_ns,lexical_ns");
    for (kind, v) in ["round", "time"].into_iter().zip(cols) {
        test32(kind, &v);
        test64(kind, &v.into_iter().map(u64::from).collect::<Vec<_>>());
    }
}
