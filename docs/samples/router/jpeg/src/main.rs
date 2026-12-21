#![forbid(unsafe_code)]
use image::{codecs::jpeg::JpegEncoder, ExtendedColorType, ImageFormat};
use std::{env, hint::black_box, time::Instant};
use zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};
use zune_jpeg::JpegDecoder;

type Frame = (usize, usize, Vec<u8>);
type Decode = fn(&[u8]) -> Option<Frame>;

fn image_rgba(data: &[u8]) -> Option<Frame> {
    let im = image::load_from_memory_with_format(data, ImageFormat::Jpeg)
        .ok()?
        .into_rgba8();
    Some((im.width() as usize, im.height() as usize, im.into_raw()))
}

fn decode(data: &[u8], color: ColorSpace) -> Option<Frame> {
    let options = DecoderOptions::default()
        .set_strict_mode(false)
        .set_max_width(usize::MAX)
        .set_max_height(usize::MAX)
        .jpeg_set_out_colorspace(color);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(data), options);
    let pixels = decoder.decode().ok()?;
    let (w, h) = decoder.dimensions()?;
    Some((w, h, pixels))
}

fn rust_expand(data: &[u8]) -> Option<Frame> {
    let (w, h, rgb) = decode(data, ColorSpace::RGB)?;
    assert_eq!(rgb.len(), w * h * 3);
    let mut rgba = Vec::with_capacity(w * h * 4);
    for pixel in rgb.chunks_exact(3) {
        rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
    }
    Some((w, h, rgba))
}

fn direct(data: &[u8]) -> Option<Frame> {
    decode(data, ColorSpace::RGBA)
}

const METHODS: [(&str, Decode); 3] = [
    ("image", image_rgba),
    ("rust", rust_expand),
    ("direct", direct),
];
const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
    [1, 0, 2],
    [0, 2, 1],
];

fn encode(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 85)
        .encode(rgb, w as u32, h as u32, ExtendedColorType::Rgb8)
        .unwrap();
    jpeg
}

fn verify(frame: &Frame, expected: &Frame) {
    assert_eq!(
        (frame.0, frame.1, frame.2.len()),
        (expected.0, expected.1, expected.2.len())
    );
    if frame.2 != expected.2 {
        let i = frame
            .2
            .iter()
            .zip(&expected.2)
            .position(|(a, b)| a != b)
            .unwrap();
        panic!("byte {i}: got {}, expected {}", frame.2[i], expected.2[i]);
    }
}

fn check(jpeg: &[u8], w: usize, h: usize) -> Frame {
    let expected = rust_expand(jpeg).unwrap();
    assert_eq!(
        (expected.0, expected.1, expected.2.len()),
        (w, h, w * h * 4)
    );
    assert!(expected.2.chunks_exact(4).all(|p| p[3] == 255));
    for (_, method) in METHODS {
        verify(&method(jpeg).unwrap(), &expected);
    }
    expected
}

fn edges() {
    for (w, h) in [
        (1, 1),
        (1, 17),
        (7, 9),
        (8, 8),
        (9, 7),
        (15, 16),
        (16, 15),
        (17, 17),
        (33, 1),
        (64, 32),
    ] {
        for color in [
            [0, 0, 0],
            [255, 255, 255],
            [255, 0, 0],
            [0, 255, 0],
            [0, 0, 255],
        ] {
            let jpeg = encode(w, h, &color.repeat(w * h));
            let out = check(&jpeg, w, h);
            for p in out.2.chunks_exact(4) {
                assert!(p[..3].iter().zip(color).all(|(x, y)| x.abs_diff(y) <= 3));
            }
        }
        let ramp: Vec<_> = (0..w * h * 3).map(|i| (i * 73) as u8).collect();
        check(&encode(w, h, &ramp), w, h);
    }
}

// FNV-1a for replay identification only.
fn tag(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf29ce484222325, |v, b| {
        (v ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}

struct Case {
    name: &'static str,
    jpeg: Vec<u8>,
    expected: Frame,
}

fn cases(confirm: bool, tiny: bool) -> Vec<Case> {
    let mut cases = Vec::new();
    // Fixed replay seeds derived from public timing files.
    let seeds = if confirm {
        [0x7511102b688112d1u64, 0xc7be0a052a547cf0]
    } else {
        [0x6df085f871f8d716u64, 0xa39e9e8001add6b7]
    };
    for (name, seed, block) in [("tiles", seeds[0], 8), ("grain", seeds[1], 1)] {
        let mut state = seed;
        let mut rgb = Vec::new();
        for _ in 0..257 * 193 * 3 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            rgb.push((state >> 56) as u8);
        }
        let sizes = if tiny {
            [(1, 1), (8, 8)]
        } else {
            [(256, 193), (257, 193)]
        };
        for (w, h) in sizes {
            let mut pixels = Vec::with_capacity(w * h * 3);
            for y in 0..h {
                for x in 0..w {
                    let i = 3 * ((y / block) * 257 + x / block);
                    pixels.extend_from_slice(&rgb[i..i + 3]);
                }
            }
            let jpeg = encode(w, h, &pixels);
            let expected = check(&jpeg, w, h);
            eprintln!(
                "{name} {w}x{h} source={:016x} bytes={} jpeg={:016x} rgba={:016x}",
                seed,
                jpeg.len(),
                tag(&jpeg),
                tag(&expected.2)
            );
            cases.push(Case {
                name,
                jpeg,
                expected,
            });
        }
    }
    cases
}

fn trials(cases: &[Case], offset: usize) {
    println!("dataset,width,height,jpeg_bytes,round,slot,method,ns");
    for r in 0..30 {
        for j in 0..cases.len() {
            let i = (j + r + offset) % cases.len();
            let c = &cases[i];
            let order = ORDERS[(r + i + offset) % 6];
            for (slot, k) in order.into_iter().enumerate() {
                let (name, method) = METHODS[k];
                let input = black_box(c.jpeg.as_slice());
                let start = Instant::now();
                let out = black_box(method(input).unwrap());
                let ns = start.elapsed().as_nanos();
                verify(&out, &c.expected);
                if r >= 6 {
                    println!(
                        "{},{},{},{},{},{},{},{}",
                        c.name,
                        out.0,
                        out.1,
                        c.jpeg.len(),
                        r - 6,
                        slot,
                        name,
                        ns
                    );
                }
            }
        }
    }
}

fn main() {
    edges();
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["check"] {
        for confirm in [false, true] {
            for tiny in [false, true] {
                cases(confirm, tiny);
            }
        }
        return;
    }
    assert_eq!(args.len(), 3, "main|confirm regular|tiny A|B");
    let data = cases(
        match args[0].as_str() {
            "main" => false,
            "confirm" => true,
            _ => panic!(),
        },
        match args[1].as_str() {
            "regular" => false,
            "tiny" => true,
            _ => panic!(),
        },
    );
    trials(
        &data,
        match args[2].as_str() {
            "A" => 0,
            "B" => 3,
            _ => panic!(),
        },
    );
}
