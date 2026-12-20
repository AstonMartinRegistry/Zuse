use std::collections::{BTreeMap, HashMap};
use str_aggregate::{aggregate, aggregate_borrowed};
#[test]
fn edges() {
    let vals = [
        "",
        "a",
        "A",
        "\0",
        "माता",
        "ß",
        "ß",
        " /",
        "É",
        "E\u{301}",
        "中",
        "👩‍🚀",
        "x\0x",
        "\u{200d}",
    ];
    for n in [0, 1, 2, 511, 512, 513, 1023, 1024, 1025, 8193] {
        let keys: Vec<_> = (0..n)
            .map(|i| {
                if (i / 512) % 2 == 1 {
                    format!("new{i}")
                } else {
                    vals[i % vals.len()].to_string()
                }
            })
            .collect();
        let items = keys.iter().enumerate().map(|(i, k)| (k.as_str(), i));
        let mut expected = BTreeMap::from([("a", vec![9000])]);
        for (key, i) in items.clone() {
            expected.entry(key).or_default().push(i);
        }
        let mut owned = HashMap::from([("a".to_string(), vec![9000])]);
        let mut boxed = HashMap::<Box<str>, _>::from([("a".into(), vec![9000])]);
        let mut borrowed = HashMap::from([("a", vec![9000])]);
        let init = |i| vec![i];
        let update = |v: &mut Vec<usize>, i| v.push(i);
        aggregate(&mut owned, items.clone(), init, update);
        aggregate(&mut boxed, items.clone(), init, update);
        aggregate_borrowed(&mut borrowed, items, init, update);
        assert_eq!(expected.len(), owned.len());
        assert_eq!(expected.len(), boxed.len());
        assert_eq!(expected.len(), borrowed.len());
        for (k, v) in expected {
            assert_eq!(v, owned[k]);
            assert_eq!(v, boxed[k]);
            assert_eq!(v, borrowed[k]);
        }
    }
}
#[test]
fn temporary_sources_and_move_only_payloads() {
    let mut map = HashMap::<String, Vec<String>>::new();
    for _ in 0..3 {
        let s = String::from("五月 十月 五月");
        aggregate(
            &mut map,
            s.split_whitespace().map(|k| (k, k.to_owned())),
            |v| vec![v],
            |vs, v| vs.push(v),
        );
    }
    assert_eq!(map["五月"].len(), 6);
    assert_eq!(map["十月"].len(), 3);
}
#[test]
fn retains_first_slice() {
    let a = "a".to_string();
    let b = a.clone();
    let mut map = HashMap::new();
    aggregate_borrowed(
        &mut map,
        [(a.as_str(), 1), (b.as_str(), 2)],
        |i| i,
        |v, i| *v += i,
    );
    assert_eq!(map.get_key_value("a").unwrap().0.as_ptr(), a.as_ptr());
    assert_eq!(map["a"], 3);
}
#[test]
fn callbacks_once_per_item_in_order() {
    use std::cell::RefCell;
    let trace = RefCell::new(Vec::new());
    let mut map = HashMap::<Box<str>, usize>::with_capacity(128);
    let mut expected = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let inputs: Vec<_> = (0..2049)
        .map(|i| {
            let key = if i == 513 {
                "new"
            } else if i % 2 == 0 {
                "a"
            } else {
                "b"
            };
            expected.push((seen.insert(key), i));
            (key, i)
        })
        .collect();
    aggregate(
        &mut map,
        inputs,
        |i| {
            trace.borrow_mut().push((true, i));
            i
        },
        |v, i| {
            trace.borrow_mut().push((false, i));
            *v = i;
        },
    );
    assert_eq!(trace.into_inner(), expected);
}
