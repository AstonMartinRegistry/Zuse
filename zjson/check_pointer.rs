#![forbid(unsafe_code)]
mod pointer;
use pointer::{resolve, resolve_mut};
use serde_json::{json, Value};
#[test]
fn compare_stock() {
    let mut keys = vec![String::new()];
    for a in [
        "",
        "☁",
        "~",
        "~0",
        "~1",
        "~01",
        "a/b",
        "0",
        "+1",
        "01",
        "\0",
        "~2",
        "18446744073709551616",
    ] {
        for b in ["", "猫", "/", "~", "~0", "~1", "00", "\t"] {
            keys.push(format!("{a}{b}"));
        }
    }
    let mut n = 0;
    for (i, k) in keys.iter().enumerate() {
        let mut obj = json!({"": false, "猫": [0,1], "a/b": 3, "~1": true, "01":null});
        obj[k] = json!([i,{"a/": i+1,"~": [5,6]}]);
        let p = k.replace('~', "~0").replace('/', "~1");
        for suffix in [
            "",
            "/0",
            "/00",
            "/-",
            "/+1",
            "/1/a~1",
            "/1/~0/0",
            "/1/~0/2",
            "/18446744073709551616",
            "/1/~0/01",
            "/1/~0/1",
            "/1/~0/",
        ] {
            for path in [
                format!("/{p}{suffix}"),
                format!("/{k}{suffix}"),
                format!("{k}{suffix}"),
            ] {
                let a = obj.pointer(&path);
                let b = resolve(&obj, &path);
                assert_eq!(a, b);
                if let (Some(x), Some(y)) = (a, b) {
                    assert!(std::ptr::eq(x, y));
                }
                let mut left = obj.clone();
                let mut right = obj.clone();
                let x = left.pointer_mut(&path);
                let y = resolve_mut(&mut right, &path);
                assert_eq!(x, y);
                if let Some(x) = x {
                    *x = Value::String("replaced".into())
                }
                if let Some(y) = y {
                    *y = Value::String("replaced".into())
                }
                assert_eq!(
                    serde_json::to_vec(&left).unwrap(),
                    serde_json::to_vec(&right).unwrap()
                );
                n += 1;
            }
        }
    }
    assert_eq!(n, 3780);
}
