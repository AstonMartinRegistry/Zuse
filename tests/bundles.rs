#[cfg(feature = "ztext")]
#[test]
fn text_exports() {
    use zuse::ztext::{aho_corasick::AhoCorasick, itoa, memchr::memmem::Finder};
    let mut buf = itoa::Buffer::new();
    let value = buf.format(i64::MIN);
    assert_eq!(value, i64::MIN.to_string());
    assert_eq!(Finder::new("-").find(value.as_bytes()), Some(0));
    assert!(AhoCorasick::new(["-", "+"]).unwrap().is_match(value));
}

#[cfg(feature = "zio")]
#[test]
fn io_exports() {
    use zuse::zio::{bstr::ByteSlice, bytes::BytesMut, ByteLines, VisitError};
    let mut buf = BytesMut::with_capacity(16);
    buf.extend_from_slice(b"abc\r\n");
    assert_eq!(buf.as_ref().find(b"bc"), Some(1));
    let mut reader = ByteLines::new(&buf[..], 3);
    let mut got = Vec::new();
    let result: Result<_, VisitError> = reader.visit(|line| {
        got.extend_from_slice(line);
        Ok(())
    });
    result.unwrap();
    assert_eq!(got, b"abc");
}

#[cfg(feature = "zsort")]
#[test]
fn sorting_exports() {
    use zuse::zsort::{itertools::Itertools, page_by};
    let rows = [4, 2, 2, 1];
    let ids: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, &key)| (key, i))
        .k_smallest_relaxed(2)
        .map(|(_, i)| i)
        .collect();
    assert_eq!(ids, [3, 1]);
    assert_eq!(page_by(&rows, 0, 2, Ord::cmp), ids);
}
