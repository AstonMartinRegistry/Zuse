include!("page_in_place.rs");
fn main() {
    let mut x: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut r = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for i in 0..20000 {
        let n = if i < 32 { i } else { r() as usize % 5000 };
        let mask = match i % 4 {
            0 => 1,
            1 => 0,
            2 => 255,
            _ => u64::MAX,
        };
        let mut v: Vec<_> = (0..n).map(|j| (r() & mask, j)).collect();
        let mut sorted = v.clone();
        sorted.sort_unstable();
        if i % 7 == 0 {
            v.sort_unstable();
        } else if i % 7 == 1 {
            v.sort_unstable_by(|a, b| b.cmp(a));
        }
        let start = match i % 5 {
            0 => 0,
            1 => usize::MAX,
            _ => r() as usize % (n + 1),
        };
        let len = match i % 9 {
            0 => 0,
            1 => usize::MAX,
            _ => r() as usize % (n + 1),
        };
        assert_eq!(
            page_in_place(&mut v, start, len, Ord::cmp),
            &sorted[start.min(n)..start.saturating_add(len).min(n)]
        );
        v.sort_unstable();
        assert_eq!(v, sorted);
    }
    println!("ZQ_RESULT: 20k in-place rank windows exact and re-sorted multisets preserved")
}
