use std::{fmt::Write, hint::black_box as bb, time::Instant};
fn compare<T: PartialEq>(name: &str, size: usize, f: impl Fn(u8) -> T) {
    assert!(f(1) == f(0), "{name}");
    let order = std::env::args().nth(1).unwrap() == "A";
    let sample = |v| {
        let t = Instant::now();
        for _ in 0..size {
            drop(bb(f(bb(v))))
        }
        t.elapsed().as_nanos()
    };
    for trial in 0..14 {
        let (a, b) = if (trial % 2 == 0) == order {
            (sample(0), sample(1))
        } else {
            let y = sample(1);
            (sample(0), y)
        };
        if trial >= 2 {
            println!("{name},{},{size},{a},{b}", trial - 2);
        }
    }
}
fn main() {
    let split = std::env::args().nth(2).unwrap();
    for k in ["rs", "paths", "json", "toml"] {
        let raw = std::fs::read_to_string(format!("{}_{}.txt", k, split)).unwrap();
        let lines: Vec<_> = raw
            .lines()
            .filter(|s| !s.is_empty() && !s.contains('\0'))
            .take(2048)
            .collect();
        assert!(lines.len() > 64);
        macro_rules! layout {
            ($lib:ident,$skip:expr) => {{
                bb(&lines)
                    .iter()
                    .map(|&s| {
                        if $skip && s.as_bytes().iter().all(|&c| (32..127).contains(&c)) {
                            return s.to_owned();
                        }
                        let i = $lib::BidiInfo::new(s, None);
                        let mut out = String::with_capacity(s.len());
                        for p in &i.paragraphs {
                            out.push_str(&i.reorder_line(p, p.range.clone()));
                        }
                        out
                    })
                    .collect::<Vec<_>>()
            }};
        }
        for skip in [false, true] {
            compare(&format!("layout-{k}-skip{skip}"), 3, |arm| {
                if arm == 0 {
                    layout!(stockbidi, skip)
                } else {
                    layout!(newbidi, false)
                }
            });
        }
        macro_rules! render {
            ($lib:ident,$cached:expr) => {{
                use $lib::Color;
                let palette = [
                    Color::Green.bold(),
                    Color::Rgb(200, 130, 120).underline(),
                    Color::Red.bold(),
                    Color::Blue.italic(),
                ];
                let mut out = String::with_capacity(lines.iter().map(|s| s.len() + 32).sum());
                if $cached {
                    let pre = palette.map(|s| s.prefix().to_string());
                    let post = palette.map(|s| s.suffix().to_string());
                    for (i, &line) in bb(&lines).iter().enumerate() {
                        out.push_str(&pre[i % 4]);
                        out.push_str(line);
                        out.push_str(&post[i % 4]);
                        out.push('\n');
                    }
                } else {
                    for (i, &line) in bb(&lines).iter().enumerate() {
                        writeln!(out, "{}", palette[i % 4].paint(line)).unwrap();
                    }
                }
                out
            }};
        }
        for cached in [false, true] {
            compare(&format!("ansi-{k}-cached{cached}"), 14, |arm| {
                if arm == 0 {
                    render!(stockansi, cached)
                } else {
                    render!(newansi, false)
                }
            });
        }
        let data = lines.join("\n");
        for level in [1, 6] {
            let z = stockinflate::deflate::compress_to_vec(data.as_bytes(), level);
            assert_eq!(
                newinflate::inflate::decompress_to_vec(&z).unwrap(),
                data.as_bytes()
            );
            compare(&format!("inflate-{k}-{level}"), 12, |arm| {
                if arm == 0 {
                    stockinflate::inflate::decompress_to_vec(bb(&z)).unwrap()
                } else {
                    newinflate::inflate::decompress_to_vec(bb(&z)).unwrap()
                }
            });
        }
    }
}
