#[cfg(feature = "direct")]
fn encode(out: &mut String, ids: &[u32]) {
    zuse::phase3::append_u32_lines(out, ids);
}

#[cfg(all(feature = "buffer", not(feature = "direct")))]
fn encode(out: &mut String, ids: &[u32]) {
    let mut buffer = itoa::Buffer::new();
    for &id in ids {
        out.push_str(buffer.format(id));
        out.push('\n');
    }
}

#[cfg(not(any(feature = "direct", feature = "buffer")))]
fn encode(out: &mut String, ids: &[u32]) {
    use std::fmt::Write;
    for id in ids {
        writeln!(out, "{id}").unwrap();
    }
}

fn main() {
    let modulus = match std::env::args().nth(1).as_deref() {
        Some("train") => 1000,
        Some("holdout") => 283,
        _ => panic!("choose train or holdout"),
    };
    let ids: Vec<u32> = (0..50000).map(|i| (i * 137) % modulus).collect();
    let mut out = String::with_capacity(ids.len() * 4);
    for _ in 0..100 {
        out.clear();
        encode(&mut out, std::hint::black_box(&ids));
        std::hint::black_box(&out);
    }
    print!("{out}");
}

#[test]
fn boundaries() {
    let mut out = String::from("prefix");
    encode(&mut out, &[]);
    encode(&mut out, &[0, 9, 10, 99, 100, 999, 1000, u32::MAX]);
    assert_eq!(out, "prefix0\n9\n10\n99\n100\n999\n1000\n4294967295\n");
}
