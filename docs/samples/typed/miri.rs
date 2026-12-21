#![forbid(unsafe_code)]
use serde_json::from_slice;
fn main() {
    let mut n = 0;
    for i in 0..=17 {
        let pad = "q".repeat(i);
        for segment in ["", "😄", "é", "abc漢字", "abcdefghABCDEFGH"] {
            let s = format!("{pad}{segment}");
            let wire = format!("\"{s}\"");
            let got = from_slice::<&str>(wire.as_bytes()).unwrap();
            assert_eq!(got, s);
            assert_eq!(got.as_ptr(), wire.as_bytes()[1..].as_ptr());
            assert_eq!(from_slice::<String>(wire.as_bytes()).unwrap(), s);
            let with_escape = format!(r#""{s}\uD83D\uDE00\n{pad}""#);
            assert_eq!(
                from_slice::<String>(with_escape.as_bytes()).unwrap(),
                format!("{s}😀\n{pad}")
            );
            let pair = format!(r#"["{s}", {with_escape}]"#);
            let a = from_slice::<Vec<String>>(pair.as_bytes()).unwrap();
            assert_eq!(a, [s, format!("{pad}{segment}😀\n{pad}")]);
            n += 4;
        }
        for bad in [
            b"\xc0\x80".as_slice(),
            b"\xff",
            b"\x80",
            b"\xe0\x9f\x80",
            b"\xf4\x90\x80\x80",
            b"\xed\xa0\x80",
            b"\xe2\x82",
            b"\x00",
            b"\x1f",
        ] {
            for suffix in [b"\"".as_slice(), b"abcde0123456789\"", br#"\tend""#] {
                let mut wire = format!("\"{pad}").into_bytes();
                wire.extend_from_slice(bad);
                wire.extend_from_slice(suffix);
                assert!(from_slice::<String>(&wire).is_err());
                n += 1;
            }
        }
    }
    println!("{n} checked parses");
}
