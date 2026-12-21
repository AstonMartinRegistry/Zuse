#![cfg(feature = "phase3")]
use zuse::{route::Decision, routing::*};
fn ordered(rows: &Rows) -> Vec<u8> {
    rows.iter()
        .flat_map(|r| {
            let mut x = r.clone();
            x.sort_unstable();
            x
        })
        .collect()
}
fn valid(rows: &Rows) -> Vec<bool> {
    rows.iter()
        .map(|r| std::str::from_utf8(r).is_ok())
        .collect()
}
fn lines(xs: &[u32]) -> String {
    xs.iter().map(|x| format!("{x}\n")).collect()
}
#[test]
fn batch_routes() {
    let a = vec![vec![b'a'; 83]; 32];
    let mut b = vec![vec![b'b'; 83]; 32];
    b[0][10] = 0;
    let route = sort(ordered, &[&a, &b]);
    assert_eq!(route.measurements().len(), 2);
    for r in [&a, &b, &vec![vec![]; 32], &vec![vec![3, 1, 2]; 32]] {
        assert_eq!(route.run(r), ordered(r));
    }
    assert!(!route.uses_candidate(&[vec![1; 83]]));
    let a = vec![vec![b'a'; 18]; 32];
    let b = vec![vec![b'b'; 21]; 32];
    let route = utf8(valid, &[&a, &b]);
    assert_eq!(route.measurements().len(), 2);
    let mut c = b.clone();
    c[1][2] = 255;
    assert_eq!(route.run(&c), valid(&c));
    c[0] = vec![0xff];
    assert!(!route.uses_candidate(&c));
    let a = vec![1; 64];
    let b = vec![999; 64];
    let route = decimal(lines, &[&a, &b]);
    assert_eq!(route.measurements().len(), 2);
    let mut c = a.clone();
    c[1] = u32::MAX;
    assert_eq!(route.run(&c), lines(&c));
    c[0] = 1000;
    assert!(!route.uses_candidate(&c));
    assert_eq!(
        decimal(lines, &[&a, &c]).decision(),
        Decision::DifferentWorkload
    );
}
#[test]
fn dictionaries() {
    let a = vec![b"missing".to_vec(); 32];
    let b = vec![b"found".to_vec(); 32];
    let base = |rows: &Rows| {
        rows.iter()
            .map(|x| x.windows(5).any(|s| s == b"found"))
            .collect::<Vec<_>>()
    };
    let small = search(&[b"found"], base, &[&a, &b]);
    assert!(!small.uses_candidate(&a));
    assert_eq!(small.run(&b), base(&b));
    let many = search(&[&b"found"[..]; 16], base, &[&a, &b]);
    assert_eq!(many.measurements().len(), 2);
    assert_eq!(many.run(&a), base(&a));
    assert_eq!(many.run(&b), base(&b));
}
