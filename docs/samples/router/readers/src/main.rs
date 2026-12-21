use bstr::io::BufReadExt;
use std::{
    hint::black_box,
    io::{BufRead, BufReader, Cursor},
    time::Instant,
};
use zuse_byte_lines::ByteLines;
const CAP: usize = 65536;
fn trim(l: &[u8]) -> &[u8] {
    if let Some(t) = l.strip_suffix(b"\n") {
        t.strip_suffix(b"\r").unwrap_or(t)
    } else {
        l
    }
}
fn run(i: usize, d: &[u8], mut f: impl FnMut(&[u8])) {
    let src = Cursor::new(d);
    match i {
        0 => ByteLines::new(BufReader::with_capacity(CAP, src), CAP - 1)
            .visit(|l| {
                f(l);
                Ok(())
            })
            .unwrap(),
        1 => BufReader::with_capacity(CAP, src)
            .for_byte_line(|l| {
                f(l);
                Ok(true)
            })
            .unwrap(),
        2 => linereader::LineReader::with_capacity(CAP, src)
            .for_each(|l| {
                f(trim(l));
                Ok(true)
            })
            .unwrap(),
        3 => {
            let mut r = BufReader::with_capacity(CAP, src);
            let mut l = vec![];
            while r.read_until(b'\n', &mut l).unwrap() > 0 {
                f(trim(&l));
                l.clear();
            }
        }
        _ => unreachable!(),
    }
}
fn check(d: &[u8]) {
    for i in 0..4 {
        let mut expected = d.split_inclusive(|&b| b == b'\n');
        run(i, d, |l| {
            assert_eq!(Some(l), expected.next().map(trim), "reader {i}")
        });
        assert!(expected.next().is_none());
    }
}
fn main() {
    check(b"");
    check(b"\r\n\n\xff\x00\r\nend\r");
    let mut boundary = vec![b'a'; CAP - 2];
    boundary.extend(b"\n\r\nxyz");
    check(&boundary);
    println!("input,bytes,lines,round,zio_ns,bstr_ns,linereader_ns,std_ns");
    for path in std::env::args().skip(1) {
        let mut src = std::fs::read(&path).unwrap();
        if !src.ends_with(b"\n") {
            src.push(b'\n');
        }
        assert!(src.split_inclusive(|&b| b == b'\n').all(|l| l.len() < CAP));
        let d = src.repeat(2097152usize.div_ceil(src.len()));
        check(&d);
        let lines = d.iter().filter(|&&b| b == b'\n').count();
        for round in 0..=24 {
            let mut ns = [0; 4];
            for j in 0..4 {
                let i = ([0, 1, 3, 2][j] + round) % 4;
                let now = Instant::now();
                for _ in 0..4 {
                    run(i, black_box(&d), |l| {
                        black_box(l);
                    });
                }
                ns[i] = now.elapsed().as_nanos();
            }
            if round > 0 {
                println!(
                    "{path},{},{lines},{round},{},{},{},{}",
                    d.len(),
                    ns[0],
                    ns[1],
                    ns[2],
                    ns[3]
                );
            }
        }
    }
}
