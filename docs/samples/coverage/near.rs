use std::{hint::black_box as bb, time::Instant};
fn main() {
    let mut x: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    for n in [127, 128, 2047, 2048, 8192, 65536, 262144] {
        for kind in [
            "random", "sorted", "reverse", "append", "swaps", "saw", "ties",
        ] {
            let mut data: Vec<u64> = (0..n as u64).collect();
            match kind {
                "random" => data.iter_mut().for_each(|v| *v = next() as u64),
                "reverse" => data.reverse(),
                "append" => data[n - n / 20..]
                    .iter_mut()
                    .for_each(|v| *v = (next() % n) as u64),
                "swaps" => {
                    for _ in 0..n / 100 {
                        data.swap(next() % n, next() % n)
                    }
                }
                "saw" => data.iter_mut().for_each(|v| *v %= 509),
                "ties" => data.iter_mut().for_each(|v| *v = (next() % 8) as u64),
                _ => {}
            }
            let mut oracle = data.clone();
            oracle.sort();
            for round in 0..14 {
                let mut timings = [0; 3];
                let count = (16384 / n).max(1);
                for k in 0..3 {
                    let j = if round % 2 == 0 {
                        (round / 2 + k) % 3
                    } else {
                        (round / 2 + 2 - k) % 3
                    };
                    let mut copies = vec![data.clone(); count];
                    let t = Instant::now();
                    for v in &mut copies {
                        match j {
                            0 => bb(v).sort_unstable(),
                            1 => zsort::baseline_sort_unstable(bb(v)),
                            _ => zsort::sort_unstable(bb(v)),
                        }
                    }
                    timings[j] = t.elapsed().as_nanos();
                    for v in copies {
                        assert_eq!(v, oracle);
                    }
                }
                if round >= 2 {
                    println!(
                        "{kind},{n},{round},{count},{},{},{}",
                        timings[0], timings[1], timings[2]
                    );
                }
            }
        }
    }
}
