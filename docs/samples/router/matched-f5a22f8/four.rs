use std::{
    collections::{hash_map::RandomState, HashMap},
    hint::black_box,
    time::Instant,
};
fn main() {
    let n = 65536;
    println!("distinct,round,zmap_ns,hashbrown_ns,std_ns,probe_ns");
    for d in [128, 4096, 32768, 65536] {
        let mut keys: Vec<_> = (0..n).map(|i| format!("component-{:08x}", i % d)).collect();
        let mut r = 4138u64;
        for i in (1..n).rev() {
            r = r.wrapping_mul(6364136223846793005).wrapping_add(1);
            keys.swap(i, (r >> 32) as usize % (i + 1));
        }
        let input: Vec<&str> = keys.iter().map(String::as_str).collect();
        let check = |size: usize, ok: bool| {
            assert_eq!(size, d);
            assert!(ok)
        };
        for rep in 0..27 {
            let h = RandomState::new();
            let mut samples = [0u128; 4];
            for &k in &[
                [0, 1, 2, 3],
                [0, 1, 3, 2],
                [0, 2, 1, 3],
                [0, 2, 3, 1],
                [0, 3, 1, 2],
                [0, 3, 2, 1],
                [1, 0, 2, 3],
                [1, 0, 3, 2],
                [1, 2, 0, 3],
                [1, 2, 3, 0],
                [1, 3, 0, 2],
                [1, 3, 2, 0],
                [2, 0, 1, 3],
                [2, 0, 3, 1],
                [2, 1, 0, 3],
                [2, 1, 3, 0],
                [2, 3, 0, 1],
                [2, 3, 1, 0],
                [3, 0, 1, 2],
                [3, 0, 2, 1],
                [3, 1, 0, 2],
                [3, 1, 2, 0],
                [3, 2, 0, 1],
                [3, 2, 1, 0],
            ][rep % 24]
            {
                let data = black_box(input.as_slice());
                let start = Instant::now();
                if k == 1 {
                    let mut map = hashbrown::HashMap::<String, usize, _>::with_capacity_and_hasher(
                        d,
                        h.clone(),
                    );
                    for &s in data {
                        *map.entry_ref(s).or_insert(0) += 1;
                    }
                    black_box(&map);
                    samples[k] = start.elapsed().as_nanos();
                    check(
                        map.len(),
                        data.iter().all(|&s| map.get(s) == Some(&(n / d))),
                    );
                } else {
                    let mut map =
                        HashMap::<String, usize, _>::with_capacity_and_hasher(d, h.clone());
                    if k == 0 {
                        str_aggregate::aggregate(
                            &mut map,
                            data.iter().map(|&s| (s, 1usize)),
                            |v| v,
                            |a, v| *a += v,
                        );
                    } else if k == 3 {
                        for &s in data {
                            if let Some(v) = map.get_mut(s) {
                                *v += 1;
                            } else {
                                map.insert(s.to_owned(), 1);
                            }
                        }
                    } else {
                        for &s in data {
                            *map.entry(s.to_owned()).or_insert(0) += 1;
                        }
                    }
                    black_box(&map);
                    samples[k] = start.elapsed().as_nanos();
                    check(
                        map.len(),
                        data.iter().all(|&s| map.get(s) == Some(&(n / d))),
                    );
                }
            }
            if rep >= 3 {
                println!(
                    "{d},{rep},{},{},{},{}",
                    samples[0], samples[1], samples[2], samples[3]
                );
            }
        }
    }
}
