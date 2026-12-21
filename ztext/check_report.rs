#![forbid(unsafe_code)]
#[path = "report.rs"]
mod direct;
use std::fmt::Write;
fn parity(rows: &[(u32, u32)]) {
    let mut want = String::new();
    for &(id, t) in rows {
        writeln!(want, "{id},{t}").unwrap()
    }
    let got = String::from_utf8(direct::report(rows)).unwrap();
    assert_eq!(want.len(), got.len());
    assert!(want == got);
}
fn main() {
    let mut jobs = vec![];
    for i in 0..3 {
        jobs.push(
            std::thread::Builder::new()
                .stack_size(32768)
                .spawn(move || {
                    let mut n = 0;
                    let mut data = Vec::with_capacity(1024);
                    for epoch in 0u32..256 {
                        data.clear();
                        for j in 0u32..1024 {
                            let x = epoch * 1024 + j;
                            let a = x.wrapping_mul(137091);
                            let b = u32::MAX - a;
                            data.push(match i {
                                0 => (x, u32::MAX - x),
                                1 => (a, b),
                                _ => (a % 10u32.pow(j % 10), b % 10u32.pow((j + 7) % 10)),
                            });
                        }
                        parity(&data);
                        n += data.len();
                    }
                    for j in 0..=128 {
                        parity(&data[..j]);
                        n += j;
                    }
                    n
                })
                .unwrap(),
        );
    }
    let count = jobs.into_iter().map(|h| h.join().unwrap()).sum::<usize>();
    println!("{count} rows, 32 KiB thread stacks, three concurrent producers, mixed widths and near-u32::MAX");
}
