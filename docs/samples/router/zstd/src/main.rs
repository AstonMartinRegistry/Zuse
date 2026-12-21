use std::{hint::black_box, io::Read, time::Instant};

fn decode(mut reader: impl Read, out: &mut [u8]) {
    reader.read_exact(out).unwrap();
    assert_eq!(reader.read(&mut [0]).unwrap(), 0);
}

fn main() {
    let reverse = std::env::args().nth(1).as_deref() == Some("reverse");
    let mut cases: [(&str, &[u8]); 5] = [
        ("lock", include_bytes!("../../../../../Cargo.lock")),
        ("rust", include_bytes!("../../../../../src/stats.rs")),
        ("csv", include_bytes!("../../../phase-three/results.csv")),
        (
            "jsonl",
            include_bytes!("../../../selected-six-7229113/ec2/webapp.jsonl"),
        ),
        ("svg", include_bytes!("../../../../../art/zuse.svg")),
    ];
    if reverse {
        cases.reverse();
    }
    println!("case,bytes,compressed,round,reps,first,ruzstd_ns,zstd_ns");
    for (name, data) in cases {
        let frame = zstd::stream::encode_all(data, 3).unwrap();
        let reps = (1usize << 20).div_ceil(data.len());
        let mut out = vec![0; data.len()];
        for round in 0..26 {
            let first = usize::from(reverse) ^ (round % 2);
            let mut ns = [0; 2];
            for arm in [first, 1 - first] {
                out.fill(0);
                let start = Instant::now();
                for _ in 0..reps {
                    let input = black_box(frame.as_slice());
                    if arm == 0 {
                        decode(
                            ruzstd::decoding::StreamingDecoder::new(input).unwrap(),
                            &mut out,
                        );
                    } else {
                        decode(
                            zstd::stream::read::Decoder::new(input)
                                .unwrap()
                                .single_frame(),
                            &mut out,
                        );
                    }
                    black_box(&out);
                }
                ns[arm] = start.elapsed().as_nanos();
                assert_eq!(out, data);
            }
            if round >= 2 {
                println!(
                    "{name},{},{},{},{reps},{first},{},{}",
                    data.len(),
                    frame.len(),
                    round - 2,
                    ns[0],
                    ns[1]
                );
            }
        }
    }
}
