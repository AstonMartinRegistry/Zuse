#![forbid(unsafe_code)]
use std::{hint::black_box, time::Instant};
use voracious_radix_sort::RadixSort;
use zuse::routing::*;
fn trial<I: ?Sized, O: Eq>(
    case: &str,
    x: &I,
    base: impl Fn(&I) -> O,
    route: impl Fn(&I) -> O,
    selected: bool,
) {
    assert!(base(x) == route(x));
    let time = |f: &dyn Fn(&I) -> O| {
        let start = Instant::now();
        for _ in 0..32 {
            drop(black_box(f(black_box(x))));
        }
        start.elapsed().as_nanos()
    };
    for i in 0..24 {
        let (a, b) = if i % 2 == 0 {
            (time(&base), time(&route))
        } else {
            let b = time(&route);
            (time(&base), b)
        };
        println!("{case},{selected},{i},{a},{b}");
    }
}
fn main() {
    let mut seed = std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    let mut rand = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    println!("case,candidate,round,base_ns,routed_ns");
    let mut rows = |n: usize, kind: &str| -> Vec<Vec<u8>> {
        (0..n)
            .map(|_| match kind {
                "runs" => {
                    let mut row = vec![0; 83];
                    for group in row.chunks_mut(11) {
                        group.fill(rand() as u8);
                    }
                    row
                }
                "ascii" => (0..8 + rand() % 25)
                    .map(|_| 32 + (rand() % 95) as u8)
                    .collect(),
                "search" => format!(
                    "row {} {} end",
                    rand(),
                    ["std", "none", "absent", "miss", "packed"][(rand() % 5) as usize]
                )
                .into_bytes(),
                _ => unreachable!(),
            })
            .collect()
    };
    let (a, b, c) = (rows(512, "runs"), rows(512, "runs"), rows(512, "runs"));
    let radix = |xs: &Rows| {
        let mut out = Vec::with_capacity(xs.iter().map(Vec::len).sum());
        for row in xs {
            let i = out.len();
            out.extend_from_slice(row);
            out[i..].voracious_sort();
        }
        out
    };
    let plan = sort(radix, &[&a, &b]);
    trial(
        "runs",
        c.as_slice(),
        radix,
        |x| plan.run(x),
        plan.uses_candidate(&c),
    );
    let tiny = vec![vec![9, 7, 6, 3, 1, 2, 5, 0, 1, 0, 6, 9]; 512];
    assert!(!plan.uses_candidate(&tiny));
    trial("tiny", tiny.as_slice(), radix, |x| plan.run(x), false);
    let (a, b, c) = (
        rows(4096, "ascii"),
        rows(4096, "ascii"),
        rows(4096, "ascii"),
    );
    let smooth = |xs: &Rows| xs.iter().map(|x| smoothutf8::verify(x)).collect::<Vec<_>>();
    let plan = utf8(smooth, &[&a, &b]);
    trial(
        "ascii",
        c.as_slice(),
        smooth,
        |x| plan.run(x),
        plan.uses_candidate(&c),
    );
    let unicode = vec!["測試文字".as_bytes().to_vec(); 4096];
    assert!(!plan.uses_candidate(&unicode));
    trial(
        "unicode",
        unicode.as_slice(),
        smooth,
        |x| plan.run(x),
        false,
    );
    let words: [&[u8]; 16] = [
        b"std", b"packed", b"itoa", b"select", b"copy", b"cached", b"memchr", b"numeric", b"place",
        b"finder", b"zuse", b"by", b"write", b"push", b"scalar", b"bound",
    ];
    let matcher = daachorse::DoubleArrayAhoCorasick::<u32>::new(words).unwrap();
    let da = |xs: &Rows| {
        xs.iter()
            .map(|row| matcher.find_iter(row).next().is_some())
            .collect::<Vec<_>>()
    };
    let (a, b, c) = (
        rows(4096, "search"),
        rows(4096, "search"),
        rows(4096, "search"),
    );
    let plan = search(&words, da, &[&a, &b]);
    trial(
        "search",
        c.as_slice(),
        da,
        |x| plan.run(x),
        plan.uses_candidate(&c),
    );
    let write = |xs: &[u32]| {
        let mut out = String::with_capacity(xs.len() * 4);
        for &x in xs {
            itoap::write_to_string(&mut out, x);
            out.push('\n');
        }
        out
    };
    let mut batch = || (0..16384).map(|_| rand() % 1000).collect::<Vec<_>>();
    let (a, b, c) = (batch(), batch(), batch());
    let plan = decimal(write, &[&a, &b]);
    trial(
        "small",
        c.as_slice(),
        write,
        |x| plan.run(x),
        plan.uses_candidate(&c),
    );
    let full = (0..16384).map(|_| rand()).collect::<Vec<_>>();
    assert!(!plan.uses_candidate(&full));
    trial("full", full.as_slice(), write, |x| plan.run(x), false);
}
