#![forbid(unsafe_code)]
#[path = "../../../../../src/search_candidate.rs"]
mod candidate;
use aho_corasick::{packed::Searcher, AhoCorasick};
use candidate::{AdaptiveSet, PairSet};
use memchr::memmem::Finder;
use std::{hint::black_box, path::Path, time::Instant};

// Independent single-word boolean Shift-And control. For each byte, start
// fresh matches at every pattern head while excluding cross-pattern carries.
struct Shift {
    heads: u64,
    ends: u64,
    masks: [u64; 256],
}
impl Shift {
    fn new(q: &[&[u8]]) -> Option<Self> {
        if q.iter().map(|p| p.len()).sum::<usize>() > 64 {
            return None;
        }
        let mut a = Self {
            heads: 0,
            ends: 0,
            masks: [0; 256],
        };
        let mut i = 0;
        for p in q {
            a.heads |= 1 << i;
            for &b in *p {
                a.masks[b as usize] |= 1 << i;
                i += 1;
            }
            a.ends |= 1 << (i - 1);
        }
        Some(a)
    }
    fn test(&self, row: &[u8]) -> bool {
        let mut s = 0u64;
        for &b in row {
            s = ((s << 1) | self.heads) & self.masks[b as usize];
            if s & self.ends != 0 {
                return true;
            }
        }
        false
    }
}

fn case(name: &str, rows: &[Vec<u8>], queries: &[&str], seed: u64, check: bool) {
    let q: Vec<_> = queries.iter().map(|s| s.as_bytes()).collect();
    let set = PairSet::new(&q).unwrap();
    let adaptive = AdaptiveSet::new(&q).unwrap();
    let ac = AhoCorasick::new(&q).unwrap();
    let da = daachorse::DoubleArrayAhoCorasick::<u32>::new(&q).unwrap();
    let shift = Shift::new(&q);
    let fs: Vec<_> = q.iter().map(Finder::new).collect();
    let packed = Searcher::new(&q);
    let common = q.iter().all(|p| p[0] == q[0][0]);
    let delimiter = |s: &[u8]| {
        memchr::memchr_iter(q[0][0], s).any(|start| q.iter().any(|p| s[start..].starts_with(p)))
    };
    let mut hits = 0;
    for row in rows {
        let yes = q.iter().any(|p| row.windows(p.len()).any(|w| w == *p));
        assert_eq!(set.is_match(row), yes);
        assert_eq!(adaptive.is_match(row), yes);
        assert_eq!(fs.iter().any(|f| f.find(row).is_some()), yes);
        assert_eq!(ac.is_match(row), yes);
        assert_eq!(da.find_iter(row).next().is_some(), yes);
        if let Some(m) = &shift {
            assert_eq!(m.test(row), yes);
        }
        if let Some(p) = &packed {
            assert_eq!(p.find(row).is_some(), yes)
        }
        if common {
            assert_eq!(delimiter(row), yes)
        }
        hits += usize::from(yes);
    }
    if check {
        return;
    }
    fn count(rows: &[Vec<u8>], f: impl Fn(&[u8]) -> bool) -> usize {
        black_box(rows).iter().filter(|s| f(black_box(s))).count()
    }
    let run = |m| match m {
        0 => count(rows, |s| set.is_match(s)),
        1 => count(rows, |s| fs.iter().any(|f| f.find(s).is_some())),
        2 => count(rows, |s| ac.is_match(s)),
        3 => count(rows, |s| packed.as_ref().unwrap().find(s).is_some()),
        4 => count(rows, delimiter),
        5 => count(rows, |s| {
            q.iter().any(|p| s.windows(p.len()).any(|w| w == *p))
        }),
        6 => count(rows, |s| adaptive.is_match(s)),
        7 => count(rows, |s| da.find_iter(s).next().is_some()),
        8 => count(rows, |s| shift.as_ref().unwrap().test(s)),
        _ => unreachable!(),
    };
    let names = [
        "pair_set",
        "finders",
        "aho",
        "packed",
        "delimiter",
        "windows",
        "adaptive",
        "daachorse",
        "shift",
    ];
    let mut ms = vec![0, 1, 2];
    if packed.is_some() {
        ms.push(3)
    }
    if common {
        ms.push(4)
    }
    ms.extend([5, 6, 7]);
    if shift.is_some() {
        ms.push(8);
    }
    let reps = if name == "dense" { 1 } else { 2 };
    let n = ms.len();
    for &m in &ms {
        assert_eq!(run(m), hits)
    }
    for round in 0..4 * n {
        for slot in 0..n {
            let j = if (round / n) % 2 == 0 {
                slot
            } else {
                n - slot - 1
            };
            let m = ms[(j + round) % n];
            let start = Instant::now();
            for _ in 0..reps {
                assert_eq!(black_box(run(m)), hits);
            }
            let ns = start.elapsed().as_nanos();
            println!(
                "{seed},{name},{},{},{hits},{round},{slot},{},{reps},{ns}",
                q.len(),
                rows.len(),
                names[m]
            );
        }
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    let arg = args.next().unwrap_or("check".into());
    let check = arg == "check";
    let seed = if check { 9381 } else { arg.parse().unwrap() };
    let mut x: u64 = seed;
    let mut rnd = || {
        x = x.wrapping_mul(6364136223846793005u64).wrapping_add(1);
        (x >> 32) as usize
    };
    if !check {
        println!("seed,case,patterns,rows,hits,round,slot,method,reps,ns");
    }
    let words = [
        "std", "packed", "itoa", "select", "copy", "cached", "memchr", "numeric", "place",
        "finder", "zuse", "by", "write", "push", "scalar", "bound",
    ];
    if let Some(dir) = args.next() {
        for split in ["forward", "reverse"] {
            let rows: Vec<Vec<u8>> = ["order8", "text8", "radix8"]
                .iter()
                .flat_map(|kind| {
                    std::fs::read_to_string(Path::new(&dir).join(format!("{kind}-{split}.csv")))
                        .unwrap()
                        .lines()
                        .map(|l| l.as_bytes().to_vec())
                        .collect::<Vec<_>>()
                })
                .collect();
            for n in [4, 5, 8, 9, 10, 11, 12, 16] {
                case(split, &rows, &words[..n], seed, check)
            }
        }
    }
    let tags = [
        "@error", "@invalid", "@timeout", "@retry", "@read", "@write", "@delete", "@refresh",
        "@failed", "@empty", "@split", "@reset", "@full", "@lost", "@slow", "@done",
    ];
    for (name, patterns, width) in [
        ("tags", tags, 64),
        ("mixed", words, 40),
        ("dense", words, 256),
    ] {
        let rows: Vec<_> = (0..2048)
            .map(|i| {
                let mut row = if name == "dense" {
                    b"stmembyst".repeat(width / 9)
                } else {
                    (0..width)
                        .map(|_| b'a' + (rnd() % 26) as u8)
                        .collect::<Vec<_>>()
                };
                if name == "dense" {
                    row.iter_mut().for_each(|b| {
                        if *b == b'y' {
                            *b = b'x'
                        }
                    });
                }
                if i % 5 == 0 {
                    let s = patterns[rnd() % patterns.len()].as_bytes();
                    let start = rnd() % (row.len() - s.len() + 1);
                    row[start..start + s.len()].copy_from_slice(s)
                }
                row
            })
            .collect();
        case(name, &rows, &patterns, seed, check)
    }

    // All selected pairs collide. Adjacent runs stay shorter than every needle.
    let chains: Vec<_> = (17..33).map(|n| "a".repeat(n)).collect();
    let refs: Vec<_> = chains.iter().map(String::as_str).collect();
    let rows = vec![b"aaaaaaaaaaaaaaaa!".repeat(4); 128];
    case("collision", &rows, &refs, seed, check);
}
