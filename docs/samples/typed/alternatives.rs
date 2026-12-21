#![forbid(unsafe_code)]
use serde::Deserialize;
use std::{hint::black_box as bb, time::Instant};
#[derive(Debug, Deserialize, PartialEq)]
struct Select {
    title: String,
    number: u64,
    body: Option<String>,
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let d = std::fs::read(&args[1]).unwrap();
    let expected: Vec<Select> = serde_json::from_slice(&d).unwrap();
    assert_eq!(expected, joint::from_slice::<Vec<Select>>(&d).unwrap());
    let mut tmp = d.clone();
    let mut buf = simd_json::Buffers::new(d.len());
    assert_eq!(
        expected,
        simd_json::serde::from_slice_with_buffers::<Vec<Select>>(&mut tmp, &mut buf).unwrap()
    );
    tmp.copy_from_slice(&d);
    assert_eq!(
        expected,
        simd_json::serde::from_slice::<Vec<Select>>(&mut tmp).unwrap()
    );
    let mut names = ["stock", "joint", "simd_fresh", "simd_reuse", "simd_ready"];
    if args[2] == "B" {
        names.reverse()
    }
    let n = (4000000 / d.len()).clamp(1, 12);
    for round in 0..25 {
        for off in 0..names.len() {
            let method = names[(round + off) % names.len()];
            let mut ready = if method == "simd_ready" {
                vec![d.clone(); n]
            } else {
                vec![]
            };
            let t = Instant::now();
            for i in 0..n {
                let out: Vec<Select> = match method {
                    "stock" => serde_json::from_slice(bb(&d)).unwrap(),
                    "joint" => joint::from_slice(bb(&d)).unwrap(),
                    "simd_fresh" => simd_json::serde::from_slice(&mut bb(&d).clone()).unwrap(),
                    "simd_reuse" => {
                        tmp.copy_from_slice(bb(&d));
                        simd_json::serde::from_slice_with_buffers(&mut tmp, &mut buf).unwrap()
                    }
                    _ => simd_json::serde::from_slice_with_buffers(bb(&mut ready[i]), &mut buf)
                        .unwrap(),
                };
                drop(bb(out));
            }
            let ns = t.elapsed().as_nanos();
            if round > 0 {
                println!("{method},{round},{n},{ns}");
            }
        }
    }
}
