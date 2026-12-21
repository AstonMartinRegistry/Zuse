#![forbid(unsafe_code)]
use std::{
    env, fs,
    hint::black_box,
    sync::{Arc, OnceLock},
    time::Instant,
};
use tokenizers::EncodeOptions;
const MODEL: &str = "../../zgpu/data/bert-base-uncased.json";
fn main() {
    let args: Vec<_> = env::args().collect();
    let arm: usize = args[3].parse().unwrap();
    let rows = fs::read_to_string(format!("{}/{}", env::var("WORK").unwrap(), args[1]))
        .unwrap()
        .lines()
        .map(|h| {
            String::from_utf8(
                h.as_bytes()
                    .chunks_exact(2)
                    .map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap())
                    .collect(),
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    let size = if args[1] == "wiki" { 25 } else { 500 };
    let query: u32 = args[2].parse().unwrap();
    let check = env::var_os("CHECK").is_some();
    let start = Instant::now();

    let old = Arc::new(OnceLock::new());
    let load = || legacy::Tokenizer::from_file(MODEL).unwrap();
    let stock = || old.get_or_init(load);
    let spawn = || {
        let cache = old.clone();
        std::thread::spawn(move || {
            cache.get_or_init(load);
        })
    };
    if matches!(arm, 0 | 1 | 2 | 7) {
        stock();
    }
    let parallel = (arm == 5).then(spawn);
    let tk = matches!(arm, 2 | 3 | 5 | 6).then(|| tokenizers::from_file(MODEL).unwrap());
    if let Some(t) = parallel {
        t.join().unwrap();
    }
    let staged = (arm == 6).then(spawn);
    let opts = EncodeOptions::no_specials()
        .without_truncation()
        .without_padding();
    let loaded = start.elapsed().as_nanos();
    let mut hits = 0;
    let mut cnt = 0;
    let mut report = Vec::new();
    let mut first = 0;
    for (i, batch) in rows.chunks(size).enumerate() {
        let id = if query == 2 {
            [
                18399, 2224, 1996, 22098, 1012, 1010, 2224, 18399, 1996, 1012, 22098, 18399,
            ][i]
        } else if query == 1 {
            if i < 4 { 22098 } else { 18399 }
        } else {
            query
        };
        let output = if arm == 7 {
            let enc = stock()
                .encode_batch(batch.iter().map(String::as_str).collect::<Vec<_>>(), false)
                .unwrap();
            enc.into_iter()
                .map(|e| {
                    (
                        e.get_ids().to_vec(),
                        (id == 0 || e.get_ids().contains(&id)).then(|| e.get_offsets().to_vec()),
                    )
                })
                .collect::<Vec<_>>()
        } else {
            batch
                .iter()
                .map(|s| {
                    let s = black_box(s.as_str());
                    let (ids, offsets) = if arm == 0 {
                        let e = stock().encode(s, false).unwrap();
                        (
                            e.get_ids().to_vec(),
                            (id == 0 || e.get_ids().contains(&id))
                                .then(|| e.get_offsets().to_vec()),
                        )
                    } else {
                        let ids = if arm == 1 {
                            stock().encode_fast(s, false).unwrap().get_ids().to_vec()
                        } else {
                            let e = tk.as_ref().unwrap().encode(s, &opts).wait().unwrap();
                            e.iter().flat_map(|t| t.ids().iter().copied()).collect()
                        };
                        let offsets = (id == 0 || ids.contains(&id)).then(|| {
                            let e = stock().encode(s, false).unwrap();
                            assert_eq!(ids, e.get_ids());
                            e.get_offsets().to_vec()
                        });
                        (ids, offsets)
                    };

                    (ids, offsets)
                })
                .collect::<Vec<_>>()
        };
        for (s, (ids, offsets)) in batch.iter().zip(&output) {
            if check {
                let e = stock().encode(s.as_str(), false).unwrap();
                assert_eq!(e.get_ids(), ids);
                assert_eq!(
                    (id == 0 || e.get_ids().contains(&id)).then(|| e.get_offsets().to_vec()),
                    *offsets
                );
            }
            if offsets.is_some() {
                hits += 1;
                if first == 0 {
                    first = i + 1
                }
            }
            cnt += ids.len();
        }
        drop(black_box(output));
        report.push((i + 1, hits, cnt, start.elapsed().as_nanos()))
    }
    if let Some(t) = staged {
        t.join().unwrap();
    }
    let on = old.get().is_some();
    drop(tk);
    drop(old);
    let complete = start.elapsed().as_nanos();
    for (i, h, c, t) in report {
        println!(
            "{} {} {} {} {} {} {} {} {} {} {}",
            args[1], query, arm, i, h, c, t, loaded, first, on, complete
        )
    }
}
