#![forbid(unsafe_code)]
#[global_allocator]
static ALLOC: zalloc::ZAlloc = zalloc::ZAlloc;
use std::{
    sync::mpsc::sync_channel,
    thread,
    time::{Duration, Instant},
};
fn main() {
    let mut seed: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let seconds: u64 = std::env::args().nth(2).unwrap().parse().unwrap();
    let mode = seed % 4;
    let start = Instant::now();
    let mut count = 0u64;
    let mut bytes = 0u64;
    while start.elapsed() < Duration::from_secs(seconds) {
        let (tx, rx) = sync_channel::<(Vec<u8>, u8, usize)>(32);
        let reader = thread::spawn(move || {
            let mut total = 0;
            for (mut v, x, n) in rx {
                assert_eq!(v.len(), n);
                assert!(v.iter().all(|&byte| byte == x));
                v.resize(n + n / 2 + 1, x ^ 111);
                assert!(v[..n].iter().all(|&byte| byte == x));
                assert!(v[n..].iter().all(|&byte| byte == x ^ 111));
                total += n as u64;
            }
            total
        });
        let mut sent = 0;
        for _ in 0..8192 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let n = match mode {
                0 => (seed % 129) as usize,
                1 => (seed % 8192) as usize,
                2 => 1 + ((seed % 19) as usize),
                _ => {
                    if seed % 65 == 0 {
                        131072 + (seed % 8192) as usize
                    } else {
                        (seed % 2048) as usize
                    }
                }
            };
            let n = if mode == 2 {
                (1usize << n).saturating_sub(1) + (seed as usize % 3)
            } else {
                n
            };
            let x = (seed >> 39) as u8;
            let v = vec![x; n];
            tx.send((v, x, n)).unwrap();
            count += 1;
            sent += n as u64;
        }
        drop(tx);
        assert_eq!(reader.join().unwrap(), sent);
        bytes += sent;
    }
    println!(
        "ZQ_RESULT: {count} object handoffs, {bytes} payload bytes verified, size class {mode}"
    );
}
