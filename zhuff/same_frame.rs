#![forbid(unsafe_code)]
use bitstream_io::{huffman::compile_read_tree, BitReader, HuffmanRead, LittleEndian as LE};
use huffman::cand::{decode, encode};
use std::{hint::black_box as bb, time::Instant};
fn integer(x: &[u8]) -> usize {
    usize::try_from(u64::from_le_bytes(x[..8].try_into().unwrap())).unwrap()
}
// Only accepts test frames produced by the encoder. Share the same frame slicing for controls.
type Tree = Box<[bitstream_io::huffman::ReadHuffmanTree<LE, u8>]>;
fn control(frame: &[u8], out: &mut [u8], mode: usize, tree: &mut Option<Tree>) {
    let lens = &frame[..256];
    let n = integer(&frame[256..]);
    let streams = frame[264] as usize;
    assert_eq!(n, out.len());
    assert!((1..=8).contains(&streams) && frame[265] < 3);
    if mode == 1 && tree.is_none() {
        let mut pairs = Vec::new();
        let mut code = 0u32;
        for len in 1..=11u8 {
            code *= 2;
            for (symbol, &l) in lens.iter().enumerate() {
                if l == len {
                    pairs.push((
                        symbol as u8,
                        (0..len).rev().map(|i| ((code >> i) & 1) as u8).collect(),
                    ));
                    code += 1;
                }
            }
        }
        *tree = Some(compile_read_tree::<LE, u8>(pairs).unwrap());
    }
    if mode == 3 {
        assert!(lens == [8; 256]);
    }
    let mut pos = 266 + 8 * streams;
    for i in 0..streams {
        let sz = integer(&frame[266 + 8 * i..]);
        let block = &frame[pos..pos + sz];
        pos += sz;
        let dst = &mut out[n * i / streams..n * (i + 1) / streams];
        match mode {
            1 => {
                let mut r = BitReader::endian(block, LE);
                for x in dst {
                    *x = r.read_huffman(tree.as_ref().unwrap()).unwrap();
                }
            }
            3 => {
                assert_eq!(dst.len(), block.len());
                for (x, &v) in dst.iter_mut().zip(block) {
                    *x = v.reverse_bits();
                }
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(pos, frame.len());
}
fn main() {
    let rev = std::env::args().nth(1).unwrap() == "B";
    let mut sets: Vec<_> = std::env::args()
        .skip(2)
        .map(|p| {
            (
                p.split('/').last().unwrap().to_owned(),
                std::fs::read(&p).unwrap(),
            )
        })
        .collect();
    for n in [256, 4096, 65536, 131072] {
        sets.push((
            format!("flat{n}"),
            (0..n).map(|i| (i * 73 + 17) as u8).collect(),
        ));
    }
    if rev {
        sets.reverse();
    }
    let names = ["zhuff", "dynamic2", "static4", "rust"];
    for (name, src) in sets {
        let mut tree = None;
        let f = encode(&src);
        let mut out = vec![0; src.len()];
        let flat = f[..256] == [8; 256];
        let count = if flat { 3 } else { 2 };
        let reps = (80000 / src.len()).clamp(1, 16);
        for r in 0..=16 {
            for j in 0..count {
                let m = (r + if rev ^ (r % 8 >= 4) { count - 1 - j } else { j }) % count;
                let m = if m == 2 { 3 } else { m };
                for (a, b) in out.iter_mut().zip(&src) {
                    *a = !*b;
                }
                let t = Instant::now();
                for _ in 0..reps {
                    if m == 0 {
                        decode(bb(&f), bb(&mut out)).unwrap()
                    } else {
                        control(bb(&f), bb(&mut out), m, &mut tree)
                    }
                }
                let ns = t.elapsed().as_nanos() / reps as u128;
                assert!(out == src, "{name} {m}");
                if r > 0 {
                    println!(
                        "{name} {} {} {} {r} {} {ns}",
                        src.len(),
                        f.len(),
                        f[264],
                        names[m]
                    );
                }
            }
        }
    }
}
