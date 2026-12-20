#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![doc = include_str!("../README.md")]
use memchr::{memchr, memchr_iter};
use std::{
    collections::TryReserveError,
    fmt,
    io::{self, BufRead, ErrorKind},
};

/// Reason a visit stopped before normal completion.
#[derive(Debug)]
#[non_exhaustive]
pub enum VisitError {
    /// Reading failed. Interrupted is retried automatically.
    Read(io::Error),
    /// The callback returned an error. This record was consumed.
    Callback(io::Error),
    /// A record exceeded the configured payload size.
    TooLong {
        /// Maximum line payload in bytes.
        limit: usize,
    },
    /// Allocating scratch space failed. Retry preserves the current line.
    Reserve(TryReserveError),
}
impl fmt::Display for VisitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(e) => write!(f, "reading line failed ({e})"),
            Self::Callback(e) => write!(f, "line callback failed ({e})"),
            Self::TooLong { limit } => write!(f, "line exceeds {limit} payload bytes"),
            Self::Reserve(e) => write!(f, "reserving line storage failed ({e})"),
        }
    }
}
impl std::error::Error for VisitError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read(e) | Self::Callback(e) => Some(e),
            Self::Reserve(e) => Some(e),
            Self::TooLong { .. } => None,
        }
    }
}
impl From<VisitError> for io::Error {
    fn from(e: VisitError) -> Self {
        match e {
            VisitError::Read(x) | VisitError::Callback(x) => x,
            VisitError::TooLong { .. } => io::Error::new(ErrorKind::InvalidData, e),
            VisitError::Reserve(_) => io::Error::new(ErrorKind::OutOfMemory, e),
        }
    }
}
/// Streaming byte records with a payload limit. Retain this object across retries.
pub struct ByteLines<R> {
    input: R,
    carry: Vec<u8>,
    limit: usize,
    discard: bool,
}

fn append(v: &mut Vec<u8>, piece: &[u8], cap: usize) -> Result<(), TryReserveError> {
    let wanted = v.len() + piece.len();
    if wanted > v.capacity() {
        let target = v.capacity().saturating_mul(2).max(wanted).min(cap);
        v.try_reserve_exact(target - v.len())?;
    }
    v.extend_from_slice(piece);
    Ok(())
}
impl<R: BufRead> ByteLines<R> {
    /// Set a payload limit in bytes, excluding LF and one optional preceding CR.
    /// A zero limit permits empty lines. No line storage is allocated up front.
    pub fn new(input: R, max_bytes: usize) -> Self {
        Self {
            input,
            carry: Vec::new(),
            limit: max_bytes,
            discard: false,
        }
    }
    /// Return the configured maximum payload length.
    pub fn max_bytes(&self) -> usize {
        self.limit
    }

    /// Borrow each line until EOF or the first error. Input may contain arbitrary bytes.
    /// A bare CR at EOF counts as data. A trailing LF emits no extra record.
    ///
    /// # Errors
    /// After TooLong, another call discards the rejected line through its
    /// terminator before delivering subsequent records. Retry read errors on
    /// the same instance to preserve a fragment. Callback errors consume the
    /// failed line. After a callback panic discard the instance.
    pub fn visit(
        &mut self,
        mut emit: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> Result<(), VisitError> {
        let limit = self.limit;
        loop {
            let buf = match self.input.fill_buf() {
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                r => r.map_err(VisitError::Read)?,
            };
            if buf.is_empty() {
                self.discard = false;
                if self.carry.is_empty() {
                    return Ok(());
                }
                let r = if self.carry.len() > limit {
                    Err(VisitError::TooLong { limit })
                } else {
                    emit(&self.carry).map_err(VisitError::Callback)
                };
                self.carry.clear();
                return r;
            }
            if self.discard {
                let used = match memchr(b'\n', buf) {
                    None => buf.len(),
                    Some(i) => {
                        self.discard = false;
                        i + 1
                    }
                };
                self.input.consume(used);
                continue;
            }
            let mut start = 0;
            for end in memchr_iter(b'\n', buf) {
                let piece = &buf[start..end];
                let result = if self.carry.is_empty() {
                    let line = piece.strip_suffix(b"\r").unwrap_or(piece);
                    if line.len() > limit {
                        Err(VisitError::TooLong { limit })
                    } else {
                        emit(line).map_err(VisitError::Callback)
                    }
                } else {
                    let tail = if piece.is_empty() {
                        if self.carry.last() == Some(&b'\r') {
                            self.carry.pop();
                        }
                        piece
                    } else {
                        piece.strip_suffix(b"\r").unwrap_or(piece)
                    };
                    let result =
                        if self.carry.len() > limit || tail.len() > limit - self.carry.len() {
                            Err(VisitError::TooLong { limit })
                        } else {
                            if let Err(e) = append(&mut self.carry, tail, limit) {
                                self.input.consume(start);
                                return Err(VisitError::Reserve(e));
                            }
                            emit(&self.carry).map_err(VisitError::Callback)
                        };
                    self.carry.clear();
                    result
                };
                start = end + 1;
                if let Err(e) = result {
                    self.input.consume(start);
                    return Err(e);
                }
            }
            let used = buf.len();
            let tail = &buf[start..];
            // Only a trailing CR can be excluded by a subsequent LF.
            let cap = limit.saturating_add(usize::from(tail.last() == Some(&b'\r')));
            if self.carry.len() > cap || tail.len() > cap - self.carry.len() {
                self.carry.clear();
                self.discard = true;
                self.input.consume(used);
                return Err(VisitError::TooLong { limit });
            }
            if let Err(e) = append(&mut self.carry, tail, cap) {
                self.input.consume(start);
                return Err(VisitError::Reserve(e));
            }
            self.input.consume(used);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scratch_limit() {
        let mut data = vec![b'a'; 1024];
        data.push(13);
        data.extend(vec![b'x'; 1 << 20]);
        data.extend(b"\nok\n");
        let mut r = ByteLines::new(io::BufReader::with_capacity(1, &data[..]), 1024);
        assert!(matches!(
            r.visit(|_| panic!()),
            Err(VisitError::TooLong { .. })
        ));
        assert!(r.carry.capacity() <= 1025);
        r.visit(|s| {
            assert_eq!(s, b"ok");
            Ok(())
        })
        .unwrap();
        assert!(r.carry.capacity() <= 1025);
    }
}
