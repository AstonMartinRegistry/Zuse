use std::collections::HashMap;

fn records(seed: u64, rows: usize) -> (u64, HashMap<String, u32>) {
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as u32
    };
    let mut counts = HashMap::new();
    let mut digest = 0_u64;
    #[cfg(feature = "reuse")]
    let mut buffers = zuse::zsystem::RecordBuffers::new(4096);
    for _ in 0..rows {
        let n = 3 + next() % 8;
        let mut fill = |line: &mut String| {
            for i in 0..n {
                if i != 0 {
                    line.push(' ');
                }
                let key = ["host", "shard", "zone", "disk"][(next() % 4) as usize];
                let id = next() % 64;
                #[cfg(not(feature = "reuse"))]
                line.push_str(&format!("{key}{id}"));
                #[cfg(feature = "reuse")]
                {
                    line.push_str(key);
                    zuse::itoa::push(line, id);
                }
            }
        };
        #[cfg(feature = "reuse")]
        let (line, upper) = buffers.write(&mut fill);
        #[cfg(not(feature = "reuse"))]
        let (line, upper) = {
            let mut line = String::new();
            fill(&mut line);
            let upper: String = line
                .bytes()
                .map(|b| {
                    if b == b' ' {
                        ','
                    } else {
                        b.to_ascii_uppercase() as char
                    }
                })
                .collect();
            (line, upper)
        };
        for b in upper.bytes() {
            digest = digest.rotate_left(5) ^ u64::from(b);
        }
        for word in line.split(' ') {
            #[cfg(feature = "reuse")]
            zuse::zsystem::increment(&mut counts, word).unwrap();
            #[cfg(not(feature = "reuse"))]
            {
                *counts.entry(word.to_owned()).or_insert(0u32) += 1;
            }
        }
    }
    (digest, counts)
}

fn main() {
    let (seed, rows) = match std::env::args().nth(1).as_deref() {
        Some("screen") => (73, 100_000),
        Some("confirm") => (991, 120_000),
        _ => panic!("use screen or confirm"),
    };
    let (digest, counts) = records(seed, rows);
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_unstable();
    println!("{digest} {sorted:?}");
}
