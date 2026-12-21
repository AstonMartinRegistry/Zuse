//! Resolve dynamic JSON Pointers with serde_json's 1.0.157 lookup semantics.
//! Invalid tilde escapes are retained. This is not a syntax validator.
use serde_json::Value;

fn index(s: &str) -> Option<usize> {
    if s.starts_with('+') || (s.starts_with('0') && s.len() != 1) {
        None
    } else {
        s.parse().ok()
    }
}

/// Return the value at a JSON Pointer, borrowing unescaped keys.
pub fn resolve<'a>(v: &'a Value, p: &str) -> Option<&'a Value> {
    if p.is_empty() {
        return Some(v);
    }
    p.strip_prefix('/')?.split('/').try_fold(v, |x, k| match x {
        Value::Object(m) => {
            if k.contains('~') {
                m.get(&k.replace("~1", "/").replace("~0", "~"))
            } else {
                m.get(k)
            }
        }
        Value::Array(a) => a.get(index(k)?),
        _ => None,
    })
}

/// Return the mutable value at a JSON Pointer, borrowing unescaped keys.
pub fn resolve_mut<'a>(v: &'a mut Value, p: &str) -> Option<&'a mut Value> {
    if p.is_empty() {
        return Some(v);
    }
    p.strip_prefix('/')?.split('/').try_fold(v, |x, k| match x {
        Value::Object(m) => {
            if k.contains('~') {
                m.get_mut(&k.replace("~1", "/").replace("~0", "~"))
            } else {
                m.get_mut(k)
            }
        }
        Value::Array(a) => a.get_mut(index(k)?),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn matches_stock_reads_and_edits() {
        let data = json!({"":[null,{"a/b":{"~1":"λ"}}], "00":false,"~2":3,"+":4,"猫":5});
        for p in [
            "",
            "no-slash",
            "/",
            "//",
            "//0",
            "//1",
            "//1/a~1b/~01",
            "//00",
            "//01",
            "//+1",
            "//-1",
            "//18446744073709551616",
            "/00",
            "/~2",
            "/~02",
            "/+",
            "/猫",
            "/not-present",
            "//0/deeper",
        ] {
            assert_eq!(
                data.pointer(p).map(std::ptr::from_ref),
                resolve(&data, p).map(std::ptr::from_ref)
            );
            let mut a = data.clone();
            let mut b = data.clone();
            if let Some(v) = a.pointer_mut(p) {
                *v = json!("changed");
            }
            if let Some(v) = resolve_mut(&mut b, p) {
                *v = json!("changed");
            }
            assert_eq!(a, b, "{p}");
        }
    }
}
