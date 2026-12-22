#![cfg(feature = "zjson-parse")]
#![forbid(unsafe_code)]

use serde::Deserialize;
use std::borrow::Cow;
use zuse::zjson_parse::{from_slice, Error, Result};

#[derive(Debug, Deserialize, PartialEq)]
struct Issue<'a> {
    number: u64,
    #[serde(borrow)]
    title: Cow<'a, str>,
    body: Option<String>,
}

#[test]
fn selective_fields_and_borrowing() -> Result<()> {
    let input = br#"[{"number":18446744073709551615,"title":"plain","body":null,
        "metadata":{"strings":["x\\y","\"","\u00e9"],"count":2}},
        {"number":0,"title":"\u96ea\n\uD83D\uDE00","body":"\t"}]"#;
    let parsed: Vec<Issue<'_>> = from_slice(input)?;
    let stock: Vec<Issue<'_>> = serde_json::from_slice(input).unwrap();
    assert_eq!(parsed, stock);
    assert!(matches!(parsed[0].title, Cow::Borrowed("plain")));
    assert!(matches!(parsed[1].title, Cow::Owned(_)));
    assert_eq!(parsed[1].title, "雪\n😀");
    assert_eq!(parsed[0].number, u64::MAX);
    assert_eq!(parsed[1].body.as_deref(), Some("\t"));
    Ok(())
}

#[test]
fn borrowed_strings_point_into_input() {
    for n in 0..=65 {
        for suffix in ["", "é", "東京", "🦀"] {
            let input = format!("\"{}{suffix}\"", "a".repeat(n));
            let text: &str = from_slice(input.as_bytes()).unwrap();
            assert_eq!(text, &input[1..input.len() - 1]);
            assert_eq!(text.as_ptr(), input.as_bytes()[1..].as_ptr());
        }
    }
}

#[test]
fn error_details_match_for_malformed_input() {
    for input in [
        b"".as_slice(),
        b"{\n\"title\":\"\\uD800\"}",
        b"{\"title\":\"\\q\"}",
        b"{\"title\":\"a\x00b\"}",
        b"{\"number\":-1,\"title\":\"x\"}",
        b"{\"title\":\"a\",\"number\":1} true",
        b"{\"title\":\"a\",\"title\":\"b\",\"number\":2}",
        b"{\"number\":1,\"title\":\"ok\",\"unused\":[1,}",
    ] {
        let err: Error = from_slice::<Issue<'_>>(input).unwrap_err();
        let stock = serde_json::from_slice::<Issue<'_>>(input).unwrap_err();
        assert_eq!(err.to_string(), stock.to_string());
        assert_eq!((err.line(), err.column()), (stock.line(), stock.column()));
        assert_eq!(err.is_data(), stock.is_data());
        assert_eq!(err.is_eof(), stock.is_eof());
    }
    for n in 0..=65 {
        for bad in [
            b"\xff".as_slice(),
            b"\xed\xa0\x80",
            b"\xc0\x80",
            b"\xf4\x90\x80\x80",
            b"\xe2\x82",
        ] {
            let mut input = format!("\"{}", "a".repeat(n)).into_bytes();
            input.extend_from_slice(bad);
            input.extend_from_slice(b"abcde0123456789\"");
            let err = from_slice::<String>(&input).unwrap_err();
            let stock = serde_json::from_slice::<String>(&input).unwrap_err();
            assert_eq!(err.to_string(), stock.to_string());
        }
    }
}

#[test]
fn numbers_and_recursion_limits() {
    let input = br#"[-9223372036854775808,0,9223372036854775807]"#;
    assert_eq!(
        from_slice::<[i64; 3]>(input).unwrap(),
        [i64::MIN, 0, i64::MAX]
    );
    let nested = format!("{}null{}", "[".repeat(130), "]".repeat(130));
    let patched = from_slice::<serde_json::Value>(nested.as_bytes()).unwrap_err();
    let stock = serde_json::from_str::<serde_json::Value>(&nested).unwrap_err();
    assert_eq!(patched.to_string(), stock.to_string());
}

#[cfg(feature = "zjson")]
#[test]
fn optional_paths_work_with_a_stock_value() -> Result<()> {
    let input = br#"{"a/b":[{"~":41}]}"#;
    let mut value: serde_json::Value = from_slice(input)?;
    assert_eq!(
        value,
        serde_json::from_slice::<serde_json::Value>(input).unwrap()
    );
    *zuse::zjson::resolve_mut(&mut value, "/a~1b/0/~0").unwrap() = 42.into();
    assert_eq!(zuse::zjson::resolve(&value, "/a~1b/0/~0").unwrap(), 42);
    Ok(())
}

#[test]
fn record_mutations_match_stock() {
    #[derive(Debug, Deserialize, PartialEq)]
    struct Cost<'a> {
        #[serde(borrow)]
        id: Cow<'a, str>,
        #[serde(borrow)]
        source: Cow<'a, str>,
        #[serde(borrow)]
        category: Cow<'a, str>,
        time: u64,
        cents: u64,
    }

    let mut n = 0usize;
    let mut compare = |bytes: &[u8]| {
        n += 1;
        let a = serde_json::from_slice::<Cost>(bytes);
        let b = zuse::zjson_parse::from_slice::<Cost>(bytes);
        match (a, b) {
            (Ok(x), Ok(y)) => {
                assert_eq!(x, y);
                for (s, t) in [(x.id, y.id), (x.category, y.category), (x.source, y.source)] {
                    assert_eq!(matches!(s, Cow::Borrowed(_)), matches!(t, Cow::Borrowed(_)));
                }
            }
            (Err(x), Err(y)) => assert_eq!(
                (
                    x.line(),
                    x.column(),
                    x.to_string(),
                    format!("{:?}", x.classify())
                ),
                (
                    y.line(),
                    y.column(),
                    y.to_string(),
                    format!("{:?}", y.classify())
                ),
                "{bytes:?}"
            ),
            _ => panic!("divergence {bytes:?}"),
        }
    };
    for len in [
        0, 1, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255, 1024, 65536,
    ] {
        for suffix in [
            "",
            r#"\uD83D\uDE03"#,
            r#"\uDE03"#,
            r#"\uD800"#,
            r#"\u00x1"#,
            "茶🙂",
            "\r",
            "\0",
            r#"\n"#,
            r#"\""#,
            "\\",
        ] {
            let a = format!(
                r#"{{"source":"{}{}","time":1,"category":"茶","cents":10,"id":"a","unknown":[1,true,{{"z":3}}]}}"#,
                "x".repeat(len),
                suffix
            );
            compare(a.as_bytes());
        }
    }
    for val in [
        "0",
        "-1",
        "null",
        "1e999",
        "18446744073709551615",
        "18446744073709551616",
        "01",
        "1.0",
        "true",
        "1",
        "100000000001",
    ] {
        compare(
            format!(r#"{{"id":"x","category":"c","time":1,"source":"z","cents":{val}}}"#)
                .as_bytes(),
        );
    }
    for part in [
        "",
        r#","id":"b""#,
        r#","extra":[1,2,3]"#,
        r#","note":"\uD800""#,
    ] {
        let mut row = format!(
            r#"{{"id":"a","source":"München 雲 \"east\"","time":1,"category":"ops","cents":1{part}}}"#
        ).into_bytes();
        for i in 0..row.len() {
            compare(&row[..i]);
            let saved = row[i];
            for b in 0..=255 {
                row[i] = b;
                compare(&row);
            }
            row[i] = saved;
        }
    }
    for depth in [126, 127, 128, 129, 512] {
        compare(
            format!(
                r#"{{"unknown":{}0{},"id":"x","category":"c","time":1,"source":"z","cents":1}}"#,
                "[".repeat(depth),
                "]".repeat(depth)
            )
            .as_bytes(),
        );
    }
    assert_eq!(n, 91_974);
}
