use std::io::{self, BufReader, ErrorKind, Read};
use zuse_byte_lines::{ByteLines, VisitError};

#[derive(Debug, PartialEq)]
enum Event {
    Line(Vec<u8>),
    Long,
}
fn expected(s: &[u8], limit: usize) -> Vec<Event> {
    let mut v = Vec::new();
    for record in s.split_inclusive(|&b| b == 10) {
        let line = match record.strip_suffix(b"\n") {
            Some(x) => x.strip_suffix(b"\r").unwrap_or(x),
            None => record,
        };
        v.push(if line.len() > limit {
            Event::Long
        } else {
            Event::Line(line.to_vec())
        });
    }
    v
}
struct Short<'a> {
    src: &'a [u8],
    step: usize,
}
impl Read for Short<'_> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.step += 1;
        if self.step % 5 == 0 {
            return Err(ErrorKind::Interrupted.into());
        }
        if self.step % 3 == 0 {
            return Err(ErrorKind::WouldBlock.into());
        }
        let n = b.len().min(self.step % 4 + 1);
        self.src.read(&mut b[..n])
    }
}
fn visit(s: &[u8], limit: usize, cap: usize) -> Vec<Event> {
    let mut r = ByteLines::new(
        BufReader::with_capacity(cap, Short { src: s, step: 0 }),
        limit,
    );
    assert_eq!(r.max_bytes(), limit);
    let mut events = Vec::new();
    for _ in 0..(s.len() + 8) * 5 {
        match r.visit(|x| {
            assert!(x.len() <= limit);
            events.push(Event::Line(x.to_vec()));
            Ok(())
        }) {
            Ok(()) => return events,
            Err(VisitError::TooLong { limit: n }) => {
                assert_eq!(limit, n);
                events.push(Event::Long);
            }
            Err(VisitError::Read(e)) if e.kind() == ErrorKind::WouldBlock => continue,
            Err(e) => panic!("{e}"),
        }
    }
    panic!("no progress")
}
#[test]
fn exhaustive() {
    for n in 0..=7 {
        for mut bits in 0..4usize.pow(n) {
            let s = (0..n)
                .map(|_| {
                    let x = [10, 13, 0, 255][bits % 4];
                    bits /= 4;
                    x
                })
                .collect::<Vec<_>>();
            for limit in [0, 1, 2, 4, 7, usize::MAX] {
                let oracle = expected(&s, limit);
                for cap in [1, 2, 7, 31] {
                    assert_eq!(visit(&s, limit, cap), oracle, "{s:?} {limit} {cap}");
                }
            }
        }
    }
}
#[test]
fn boundaries() {
    for n in [0, 1, 2, 31, 32, 33, 8191, 8192, 8193, 65535] {
        let mut data = vec![b'x'; n];
        data.extend(b"\r\nok\n");
        data.extend(vec![b'y'; n]);
        data.extend(b"\r");
        for limit in [n.saturating_sub(1), n, n + 1] {
            let mut r = ByteLines::new(BufReader::with_capacity(8192, &data[..]), limit);
            let mut got = vec![];
            loop {
                match r.visit(|line| {
                    got.push(Event::Line(line.to_vec()));
                    Ok(())
                }) {
                    Ok(()) => break,
                    Err(VisitError::TooLong { .. }) => got.push(Event::Long),
                    Err(e) => panic!("{e}"),
                }
            }
            assert_eq!(got, expected(&data, limit));
        }
    }
}
#[test]
fn consumer_errors() {
    for cap in [1, 2, 4, 20] {
        let data = b"1234\none\n\n\xff\xfe\r\nabc";
        let mut r = ByteLines::new(BufReader::with_capacity(cap, &data[..]), 3);
        let mut got = vec![];
        loop {
            match r.visit(|x| {
                got.push(Event::Line(x.to_vec()));
                Err(ErrorKind::WouldBlock.into())
            }) {
                Ok(()) => break,
                Err(VisitError::TooLong { .. }) => got.push(Event::Long),
                Err(VisitError::Callback(e)) => assert_eq!(e.kind(), ErrorKind::WouldBlock),
                Err(e) => panic!("{e}"),
            }
        }
        assert_eq!(expected(data, 3), got);
        r.visit(|_| panic!("duplicate EOF")).unwrap();
    }
}
#[test]
fn zero_copy_and_invalid_data() {
    let data = b"a\n\0\xff\nb";
    let mut r = ByteLines::new(&data[..], 2);
    r.visit(|s| {
        if s != b"b" {
            assert!(data.as_ptr_range().contains(&s.as_ptr()));
        }
        Ok(())
    })
    .unwrap();
    let mut r = ByteLines::new(&data[..], 0);
    let e: io::Error = r.visit(|_| panic!("unexpected line")).unwrap_err().into();
    assert_eq!(e.kind(), ErrorKind::InvalidData);
}
#[test]
fn huge_stream() {
    let source = io::repeat(b'x').take(16 << 20).chain(&b"\nnext\r\n"[..]);
    let mut r = ByteLines::new(BufReader::with_capacity(257, source), 32);
    assert!(matches!(
        r.visit(|_| panic!("early callback")),
        Err(VisitError::TooLong { limit: 32 })
    ));
    let mut n = 0;
    r.visit(|s| {
        assert_eq!(s, b"next");
        n += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(n, 1);
}
