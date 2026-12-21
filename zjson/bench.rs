//! Time stock and Zuse JSON Pointer lookups on the same parsed-value workload.
//! See zjson/README.md for inputs and how to compare parser builds.
#![forbid(unsafe_code)]
use serde_json::Value;
use std::{env, error::Error, fs, hint::black_box, time::Instant};
use zuse::zjson::{resolve, resolve_mut};

fn verify(input: &[u8], paths: &[String], dump: bool) -> Result<(), serde_json::Error> {
    let mut reference: Value = serde_json::from_slice(input)?;
    let mut candidate = reference.clone();
    if dump {
        println!("{}", serde_json::to_string(&reference)?);
    }
    for p in paths {
        let a = reference.pointer(p);
        let b = resolve(&reference, p);
        assert_eq!(a.map(std::ptr::from_ref), b.map(std::ptr::from_ref));
    }
    for p in paths {
        let a = reference.pointer_mut(p);
        let b = resolve_mut(&mut candidate, p);
        assert_eq!(a, b);
        if let (Some(x), Some(y)) = (a, b) {
            *x = Value::Null;
            *y = Value::Null;
        }
    }
    assert_eq!(candidate, reference);
    if dump {
        println!("{}", serde_json::to_string(&candidate)?);
    }
    Ok(())
}

fn measure<const EDIT: bool, const HELPER: bool>(
    input: &[u8],
    paths: &[String],
    repeats: usize,
) -> (u128, usize) {
    let start = Instant::now();
    let mut hits = 0;
    for _ in 0..repeats {
        let mut document: Value = serde_json::from_slice(black_box(input)).unwrap();
        for p in paths {
            let p = black_box(p.as_str());
            if EDIT {
                let value = if HELPER {
                    resolve_mut(&mut document, p)
                } else {
                    document.pointer_mut(p)
                };
                if let Some(v) = value {
                    hits += usize::from(!v.is_null());
                    *v = Value::Null;
                }
            } else {
                let value = if HELPER {
                    resolve(&document, p)
                } else {
                    document.pointer(p)
                };
                hits += usize::from(black_box(value).is_some_and(|v| !v.is_null()));
            }
        }
        black_box(&document);
    }
    (start.elapsed().as_nanos(), hits)
}

fn run<const EDIT: bool>(input: &[u8], paths: &[String], repeats: usize, reverse: bool) {
    let op = if EDIT { "edit" } else { "read" };
    for round in 0..=8 {
        let (stock, helper) = if (round % 2 == 0) ^ reverse {
            let a = measure::<EDIT, false>(input, paths, repeats);
            (a, measure::<EDIT, true>(input, paths, repeats))
        } else {
            let b = measure::<EDIT, true>(input, paths, repeats);
            (measure::<EDIT, false>(input, paths, repeats), b)
        };
        assert_eq!(stock.1, helper.1);
        if round > 0 {
            println!(
                "{op} {} {round} {repeats} {} {}",
                paths.len(),
                stock.0,
                helper.0
            );
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    if !(2..=4).contains(&args.len()) {
        return Err(
            "usage: zjson DOCUMENT.json PATHS.json [REPEATS] [forward|reverse|verify]".into(),
        );
    }
    let input = fs::read(&args[0])?;
    let paths: Vec<String> = serde_json::from_slice(&fs::read(&args[1])?)?;
    let repeats = args.get(2).map_or("1", String::as_str).parse::<usize>()?;
    let order = args.get(3).map_or("forward", String::as_str);
    if repeats == 0 || paths.is_empty() || !matches!(order, "forward" | "reverse" | "verify") {
        return Err("provide paths, a positive repeat count and a valid order".into());
    }
    verify(&input, &paths, order == "verify")?;
    match order {
        "verify" => (),
        "reverse" => {
            run::<true>(&input, &paths, repeats, true);
            run::<false>(&input, &paths, repeats, true);
        }
        _ => {
            run::<false>(&input, &paths, repeats, false);
            run::<true>(&input, &paths, repeats, false);
        }
    }
    Ok(())
}
