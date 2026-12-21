//! Blocking, length-prefixed messages on a fragmented byte stream.
//! Errors terminate this stream. Earlier deliveries are never rolled back.
//! Complete frames are emitted immediately, including before a malformed frame.
#![forbid(unsafe_code)]
use bytes::{Buf, Bytes, BytesMut};
use std::io::{self, Error, ErrorKind, Read};
pub const MAX: usize = 1 << 20;
pub const QUEUE: usize = 32;
pub const CHUNK: usize = 57;

/// Deliver immediately to a blocking consumer. Bound retained outputs separately.
/// See [recent] for the 32-message history from the fragmented-read workload.
/// Interrupted is retried. Other I/O failures (including WouldBlock) are terminal.
pub fn deliver(
    mut source: impl Read,
    mut consume: impl FnMut(Bytes) -> io::Result<()>,
) -> io::Result<()> {
    let mut staging: Option<BytesMut> = None;
    let mut buf = [0u8; CHUNK];
    loop {
        let n = match source.read(&mut buf) {
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
            Ok(0) => break,
            Ok(n) if n <= CHUNK => n,
            Ok(_) => return Err(Error::new(ErrorKind::InvalidData, "invalid read count")),
        };
        let b = staging.get_or_insert_with(|| BytesMut::with_capacity(4096));
        b.extend_from_slice(&buf[..n]);
        // Before each read there are fewer than MAX+4 unconsumed bytes.
        debug_assert!(b.len() <= MAX + 3 + CHUNK);
        while b.len() >= 4 {
            let size = u32::from_be_bytes(b[..4].try_into().unwrap());
            if size > MAX as u32 {
                return Err(Error::new(ErrorKind::InvalidData, "message too large"));
            }
            let size = size as usize;
            if b.len() - 4 < size {
                break;
            }
            b.advance(4);
            consume(b.split_to(size).freeze())?;
        }
    }
    if staging.as_ref().is_some_and(|b| !b.is_empty()) {
        return Err(Error::new(ErrorKind::UnexpectedEof, "partial frame"));
    }
    Ok(())
}

/// Process each frame in order and keep only the most recent 32 shared outputs.
/// Consumer errors stop processing. A blocked consumer naturally stops reads.
/// A cloned Bytes can retain its entire allocation beyond the history limit.
pub fn recent(
    source: impl Read,
    mut process: impl FnMut(&Bytes) -> io::Result<()>,
) -> io::Result<std::collections::VecDeque<Bytes>> {
    let mut q = std::collections::VecDeque::new();
    deliver(source, |frame| {
        process(&frame)?;
        if q.len() == QUEUE {
            q.pop_front();
        }
        q.push_back(frame);
        Ok(())
    })?;
    Ok(q)
}
#[cfg(test)]
mod tests {
    use super::*;
    const FRAG: [usize; 11] = [1, 3, 9, 16, 7, 23, 4, 57, 17, 8, 2];
    struct Frag<'a> {
        bytes: &'a [u8],
        step: usize,
    }
    impl Read for Frag<'_> {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            self.step += 1;
            if self.step % 13 == 0 {
                return Err(ErrorKind::Interrupted.into());
            }
            let n = FRAG[(self.step - 1 - self.step / 13) % FRAG.len()].min(out.len());
            self.bytes.read(&mut out[..n])
        }
    }
    fn wire(rows: &[Vec<u8>]) -> Vec<u8> {
        let mut b = Vec::new();
        for r in rows {
            b.extend((r.len() as u32).to_be_bytes());
            b.extend(r)
        }
        b
    }
    fn parse(b: &[u8]) -> io::Result<Vec<Bytes>> {
        let mut out = vec![];
        deliver(Frag { bytes: b, step: 0 }, |m| {
            out.push(m);
            Ok(())
        })?;
        Ok(out)
    }
    #[test]
    fn original_fragments_and_pinned_outputs() {
        let mut rows: Vec<_> = (0..1024usize)
            .map(|i| vec![(i % 256) as u8; i % 99])
            .collect();
        for n in [0, 1, 4095, 4096, 4097, 65535, MAX] {
            rows.push(vec![0xff; n]);
        }
        let expected = wire(&rows);
        let got = parse(&expected).unwrap();
        assert_eq!(got, rows);
        let mut seq = rows.iter();
        let recent = recent(
            Frag {
                bytes: &expected,
                step: 0,
            },
            |x| {
                assert_eq!(x.as_ref(), seq.next().unwrap().as_slice());
                Ok(())
            },
        )
        .unwrap();
        assert!(seq.next().is_none());
        assert_eq!(recent.len(), QUEUE);
        assert!(recent.iter().eq(got[got.len() - QUEUE..].iter()));
    }
    #[test]
    fn frame_errors() {
        assert!(parse(&[]).unwrap().is_empty());
        for n in [MAX as u32 + 1, u32::MAX] {
            assert_eq!(
                parse(&n.to_be_bytes()).unwrap_err().kind(),
                ErrorKind::InvalidData
            );
        }
        let b = wire(&[vec![0; 127]]);
        for n in 1..b.len() {
            assert_eq!(parse(&b[..n]).unwrap_err().kind(), ErrorKind::UnexpectedEof)
        }
    }
    #[test]
    fn saturation_and_cancel() {
        let mut seen = 0;
        let data = wire(&vec![vec![77]; 100]);
        let result = recent(&data[..], |x| {
            assert_eq!(&x[..], &[77]);
            seen += 1;
            if seen == 4 {
                return Err(ErrorKind::BrokenPipe.into());
            }
            Ok(())
        });
        assert_eq!(result.unwrap_err().kind(), ErrorKind::BrokenPipe);
        assert_eq!(seen, 4);
    }
    #[test]
    fn previous_complete_frames_on_error() {
        let mut buf = wire(&vec![vec![]; 35]);
        buf.extend(u32::MAX.to_be_bytes());
        let mut seen = 0;
        let result = deliver(&buf[..], |_| {
            seen += 1;
            Ok(())
        });
        assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidData);
        assert_eq!(seen, 35);
    }
    #[test]
    fn terminal_read_errors() {
        struct Block;
        impl Read for Block {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(ErrorKind::WouldBlock.into())
            }
        }
        assert_eq!(
            deliver(Block, |_| panic!()).unwrap_err().kind(),
            ErrorKind::WouldBlock
        );
    }
}
