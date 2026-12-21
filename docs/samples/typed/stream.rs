#![forbid(unsafe_code)]
use serde::Deserialize;
use std::borrow::Cow;

#[derive(Deserialize, Debug, PartialEq)]
struct Record<'a> {
    #[serde(borrow)]
    title: Cow<'a, str>,
    number: u64,
    body: Option<String>,
}

macro_rules! read {
    ($parser:ident, $input:expr, $ty:ty, $convert:expr) => {{
        let mut stream = $parser::Deserializer::from_slice($input).into_iter::<$ty>();
        let mut events = Vec::new();
        for _ in 0..8 {
            let item = stream.next().map(|r| {
                r.map($convert).map_err(|e| {
                    (
                        e.to_string(),
                        format!("{:?}", e.classify()),
                        e.line(),
                        e.column(),
                    )
                })
            });
            let done = item.is_none();
            events.push((stream.byte_offset(), item));
            if done {
                break;
            }
        }
        assert!(events.last().unwrap().1.is_none());
        events
    }};
}
fn typed(x: Record<'_>) -> (bool, String, u64, Option<String>) {
    (
        matches!(x.title, Cow::Borrowed(_)),
        x.title.into_owned(),
        x.number,
        x.body,
    )
}
fn compare(input: &[u8]) {
    let a = read!(stock, input, Record<'_>, typed);
    let b = read!(patched, input, Record<'_>, typed);
    assert_eq!(a, b, "typed {input:?}");
    let a = read!(stock, input, &stock::value::RawValue, |x| x.get());
    let b = read!(patched, input, &patched::value::RawValue, |x| x.get());
    assert_eq!(a, b, "raw {input:?}");
    let a = read!(stock, input, stock::Value, |x| x.to_string());
    let b = read!(patched, input, patched::Value, |x| x.to_string());
    assert_eq!(a, b, "value {input:?}");
}
fn main() {
    let mut count = 0;
    let first = br#"{"title":"x\n","number":1,"body":"\uD83D\uDE00"}"#;
    let last = br#"{"title":"ok","number":3}"#;
    let mut cases = 0;
    for offset in 0..=16 {
        for field in ["title", "ignored", "body"] {
            for payload in [
                b"".as_slice(),
                "éä🦀漢字".as_bytes(),
                br#"\"\\\t"#,
                br#"\u0000"#,
                br#"\uD83D\uDE00"#,
                br#"\uD83D"#,
                br#"\uDC80"#,
                br#"\u00FG"#,
                b"abc\x00",
                b"\xff",
                b"\xf0\x9f",
                b"\xed\xa0\x80",
                b"\xc0\x80",
                b"\xe2\x82\xac",
                b"\x7f",
                b"\\",
            ] {
                let mut data = Vec::from(first.as_slice());
                data.extend_from_slice(b"\r\n");
                data.extend_from_slice(br#"{"number":2,"#);
                if field != "title" {
                    data.extend_from_slice(br#""title":"hi","#);
                }
                data.extend_from_slice(format!("\"{field}\":\"{}", "a".repeat(offset)).as_bytes());
                data.extend_from_slice(payload);
                data.extend_from_slice(b"\"}\n");
                data.extend_from_slice(last);
                for end in first.len()..=data.len() {
                    compare(&data[..end]);
                    count += 1;
                }
                cases += 1;
            }
        }
    }
    println!(
        "{cases} streams, {count} prefixes, {} differential checks",
        count * 3
    );
}
