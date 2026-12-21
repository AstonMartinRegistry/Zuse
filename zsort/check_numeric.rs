#![forbid(unsafe_code)]
#![allow(dead_code)]
mod numpage;
#[path = "../src/sort.rs"]
mod sort;
fn main() {
    let mut x: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut rng = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize
    };
    for i in 0..12000 {
        let n = match i % 10 {
            0 => 8191,
            1 => 8192,
            2 => 8193,
            3 => 2048,
            4 => 50000,
            _ => rng() % 26000,
        };
        let shift = rng() % 32;
        let c = rng() as u32;
        let mut v: Vec<u32> = (0..n)
            .map(|j| {
                let r = rng() as u32;
                match i % 13 {
                    0 => r % 501,
                    1 => r % 1000,
                    2 => r % 100_000,
                    3 => r >> shift,
                    4 => u32::MAX - (r % 513),
                    5 => {
                        if j % 32 == 0 {
                            r
                        } else {
                            c
                        }
                    }
                    6 => {
                        if j % 7 == 0 {
                            r
                        } else {
                            r % 5000
                        }
                    }
                    7 => c.wrapping_add(r % 3),
                    8 => 0,
                    9 => r % 2,
                    10 => r % 65537,
                    _ => r,
                }
            })
            .collect();
        if i % 11 == 0 {
            v.sort_unstable();
        } else if i % 11 == 1 {
            v.sort_unstable_by(|a, b| b.cmp(a));
        }
        let desc = rng() % 2 == 0;
        let keys: Vec<_> = v.iter().map(|&a| if desc { !a } else { a }).collect();
        let mut want: Vec<_> = (0..n).collect();
        want.sort_by_key(|&j| keys[j]);
        let o = match i % 8 {
            0 => 0,
            1 => n,
            2 => n.saturating_sub(1),
            3 => usize::MAX,
            4 => 96,
            _ => rng() % (n + 1),
        };
        let limit = match i % 9 {
            0 => 0,
            1 => usize::MAX,
            2 => 1,
            3 => 96,
            4 => n / 2,
            _ => rng() % 101,
        };
        assert_eq!(
            numpage::page(&keys, o, limit),
            &want[o.min(n)..o.saturating_add(limit).min(n)],
            "n={n} i={i}"
        );
    }
    println!("12000 stable ascending or descending numeric pages matched including extremes");
}
