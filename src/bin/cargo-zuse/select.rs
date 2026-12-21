//! Compare feature-gated implementations in the actual release binary.
use super::*;
use std::collections::BTreeSet;

fn features(s: &str) -> Result<BTreeSet<&str>> {
    let mut set = BTreeSet::new();
    for f in s.split(',') {
        if f.is_empty()
            || f.starts_with('-')
            || !f
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-+".contains(&b))
            || !set.insert(f)
        {
            return Err(format!("expected distinct local Cargo features, got {s:?}").into());
        }
    }
    Ok(set)
}

fn plans(x: &Options) -> Result<Vec<Option<String>>> {
    if x.confirm_args.is_empty() || x.confirm_args == x.args {
        return Err("use --confirm-arg with a different, held-out workload".into());
    }
    if x.candidates.is_empty() {
        return Err("provide at least one --candidate feature set".into());
    }
    let base = x
        .features
        .as_deref()
        .map(features)
        .transpose()?
        .unwrap_or_default();
    let mut plans = vec![x.features.clone()];
    for candidate in &x.candidates {
        let added = features(candidate)?;
        if !base.is_disjoint(&added) {
            return Err("candidate repeats a baseline feature".into());
        }
        let merged = Some(base.union(&added).copied().collect::<Vec<_>>().join(","));
        if plans.contains(&merged) {
            return Err("duplicate feature combination".into());
        }
        plans.push(merged);
    }
    Ok(plans)
}

// Selection only. Keep the compiler tuner and runtime router independent.
fn qualifies(pairs: &[[u64; 2]]) -> bool {
    let (speed, wins) = score(pairs);
    let n = pairs.len();
    if passes(speed, wins, n) {
        return true;
    }
    // Reject small apparent gains driven by one execution order. The caller
    // alternates the first binary and always supplies an even number of pairs.
    n >= 10
        && speed >= 1.005
        && wins * 10 >= 9 * n
        && (0..2).all(|offset| {
            pairs
                .iter()
                .skip(offset)
                .step_by(2)
                .filter(|[a, b]| *a as f64 / *b as f64 >= 1.0025)
                .count()
                * 2
                > n / 2
        })
}

pub(super) fn select(mut x: Options) -> Result<()> {
    let plans = plans(&x)?;
    fs::create_dir(&x.out)?;
    x.out = fs::canonicalize(&x.out)?;
    let mut builds = vec![];
    let mut bins = vec![];
    for (i, features) in plans.iter().enumerate() {
        x.features.clone_from(features);
        let label = if i == 0 {
            "baseline".to_owned()
        } else {
            format!("candidate-{i}")
        };
        let (bin, mut info) = build(&x, &label, "")?;
        info["features"] = json!(features);
        info["executable"] = json!(bin.strip_prefix(&x.out)?);
        builds.push(info);
        bins.push(bin);
    }

    let mut timings = vec![];
    let mut best = 0;
    let mut peak = 1.0;
    for (stage, args) in [("screen", &x.args), ("confirm", &x.confirm_args)] {
        let confirm = stage == "confirm";
        if confirm && best == 0 {
            break;
        }
        let mut expected = None;
        run(&bins[0], args, &mut expected, x.timeout)?;
        for i in 1..bins.len() {
            if confirm && i != best {
                continue;
            }
            let pair = [bins[0].as_path(), bins[i].as_path()];
            run(pair[1], args, &mut expected, x.timeout)?;
            let pairs = measure(&x, pair, args, &mut expected, i + usize::from(confirm))?;
            let (speed, wins) = score(&pairs);
            let pass = qualifies(&pairs);
            println!("{stage} candidate-{i} {speed:.3}x {wins}/{} wins", x.pairs);
            timings.push(json!({"stage":stage,"candidate":i,"paired_ns":pairs,
                "median_speedup":speed,"wins":wins,"passed":pass}));
            if confirm {
                if !pass {
                    best = 0;
                }
                break;
            }
            if pass && speed > peak {
                best = i;
                peak = speed;
            }
        }
    }

    // Point to the measured artifact. Rebuilding it could change layout or flags.
    let info = json!({"schema":1,"mode":"select","policy":"paired-v2","bin":x.bin,"package":x.package,
        "os":env::consts::OS,"arch":env::consts::ARCH,"offline":x.offline,
        "timeout_seconds":x.timeout.as_secs(),"builds":builds,"timings":timings,
        "selected":best,"features":plans[best],"executable":builds[best]["executable"]});
    fs::write(
        x.out.join("results.json"),
        serde_json::to_vec_pretty(&info)?,
    )?;
    let label = builds[best]["profile"].as_str().unwrap_or("baseline");
    println!(
        "Selected {label} · features {}",
        plans[best].as_deref().unwrap_or("defaults")
    );
    println!("Binary  {}", bins[best].display());
    println!("Report  {}", x.out.join("results.json").display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn small_gains_need_strong_evidence() {
        let mut v = [[1007, 1000]; 10];
        assert!(qualifies(&v));
        assert!(!qualifies(&v[..8]));
        let biased: Vec<_> = [[1011, 1000], [1001, 1000]]
            .into_iter()
            .cycle()
            .take(10)
            .collect();
        assert!(!qualifies(&biased));
        assert!(!qualifies(&[[1004, 1000]; 10]));
        v[1] = [999, 1000];
        assert!(qualifies(&v));
        v[3] = [999, 1000];
        assert!(!qualifies(&v));
        assert!(qualifies(&[[1040, 1000]; 6]));
    }

    #[test]
    fn independent_candidates_and_holdout() {
        let p = |s: &str| {
            plans(
                &parse(
                    format!("--bin app --out run {s} -- train")
                        .split_whitespace()
                        .map(str::to_owned)
                        .collect(),
                    true,
                )
                .unwrap(),
            )
        };
        for s in [
            "--candidate a",
            "--candidate a --confirm-arg train",
            "--confirm-arg test",
            "--candidate a,b --candidate b,a --confirm-arg test",
            "--features a --candidate a --confirm-arg test",
            "--candidate a, --confirm-arg test",
            "--candidate --all-features --confirm-arg test",
        ] {
            assert!(p(s).is_err(), "{s}");
        }
        assert_eq!(
            p("--features base --candidate a --candidate b,a --confirm-arg test").unwrap(),
            vec![
                Some("base".into()),
                Some("a,base".into()),
                Some("a,b,base".into())
            ]
        );
    }
}
