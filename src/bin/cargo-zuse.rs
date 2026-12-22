//! Build and compare a trusted, repeatable batch command. No manifest editing.
#![forbid(unsafe_code)]
use serde_json::{json, Value};
use std::{
    env, fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "cargo-zuse/select.rs"]
mod select;
const HELP: &str = "Zuse · Compare Rust release builds

  cargo zuse inspect [--offline]
      List binaries, dependencies and potential comparisons.
  cargo zuse tune --bin NAME --out NEW_DIR [OPTIONS] -- ARGS...
      Compare compiler profiles. Default 6 pairs per input.
  cargo zuse select --bin NAME --out NEW_DIR --candidate FEATURES --confirm-arg ARG [OPTIONS] -- ARGS...
      Compare feature sets. Default 10 pairs per input. Use a distinct confirmation input.

Options
  --package NAME      Select a workspace package
  --features A,B      Enable common features in every build
  --candidate A,B     Add one feature set to compare (select only, repeatable)
  --confirm-arg ARG   Repeat for each argument of the second workload
  --pairs N           Even number of pairs from 4 to 100
  --timeout SECONDS   Per workload invocation, default 60
  --offline           Use cached dependencies
  --locked            Always enabled. A current Cargo.lock is required.

Example in docs/samples/record-reuse
  cargo zuse select --bin record-reuse --out .zuse-run --candidate reuse --confirm-arg confirm -- screen

Run from a trusted project with a repeatable, finite job and no side effects.
Stdin is closed. Stdout must be deterministic, nonblank and at most 1 MiB.
Read results.json in NEW_DIR for measurements. The manifest stays unchanged.";
const PROFILES: [(&str, &str); 4] = [
    ("baseline", ""),
    ("single", "[profile.release]\ncodegen-units = 1\n"),
    (
        "thin",
        "[profile.release]\nlto = \"thin\"\ncodegen-units = 1\n",
    ),
    (
        "fat",
        "[profile.release]\nlto = \"fat\"\ncodegen-units = 1\n",
    ),
];
fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}
fn tokenizer_advice(version: &str) -> &'static str {
    match version {
        "0.23.2" => "Time the current encoder first. Only unmodified 0.23.2 can use wordpiece-0232.patch. Evaluate migration to 1.0 separately.",
        "1.0.0" => "Use this version as the control. Test ztoken separately on its pinned upstream commit with legacy punctuation disabled.",
        _ => "Keep this version as the control. Check its source and API before testing alternatives. No direct version match for the Zuse patches.",
    }
}
fn inspect(offline: bool) -> Result<()> {
    let mut cmd = cargo();
    cmd.args(["metadata", "--format-version", "1", "--locked"]);
    if offline {
        cmd.arg("--offline");
    }
    let out = cmd.stderr(Stdio::inherit()).output()?;
    if !out.status.success() {
        return Err("cargo metadata failed".into());
    }
    let data: Value = serde_json::from_slice(&out.stdout)?;
    let mut packages = std::collections::BTreeMap::<String, Vec<String>>::new();
    let members = data["workspace_members"].as_array().ok_or("No workspace")?;
    println!("Workspace: {} member(s)", members.len());
    for pkg in data["packages"].as_array().ok_or("No resolved packages")? {
        let name = pkg["name"].as_str().ok_or("missing name")?;
        if members.contains(&pkg["id"]) {
            for target in pkg["targets"].as_array().ok_or("No targets")? {
                if target["kind"][0] == "bin" {
                    let features = target["required-features"]
                        .as_array()
                        .map(|fs| {
                            fs.iter()
                                .filter_map(Value::as_str)
                                .collect::<Vec<_>>()
                                .join(",")
                        })
                        .unwrap_or_default();
                    let extra = if features.is_empty() {
                        String::new()
                    } else {
                        format!(" --features {features}")
                    };
                    println!(
                        "  --package {name} --bin {}{extra}",
                        target["name"].as_str().unwrap_or("?")
                    );
                }
            }
        }
        packages
            .entry(name.into())
            .or_default()
            .push(pkg["version"].as_str().unwrap_or("?").to_owned());
    }
    println!("{} distinct package names in the resolved graph. Includes optional platform and development dependencies.",packages.len());
    for (name, versions) in packages {
        if versions.len() > 1 {
            println!("Review duplicate packages: {name} {} (check cargo tree -d before changing versions)",versions.join(", "));
        }
        if name == "tokenizers" {
            for version in &versions {
                println!("  tokenizers {version} — {}", tokenizer_advice(version));
            }
            println!("  Trace the active dependency with cargo tree --locked. Compare every token ID, special token and required offset before timing.");
            println!("  Guide: https://github.com/bleuclid/zuse/tree/main/ztoken#agent-checklist");
            continue;
        }
        let note = match name.as_str() {
   "serde_json"=>"For text-heavy typed JSON, benchmark zjson-parse via zuse::zjson_parse::from_slice against your existing parser. Check error parity. Keep serde_json for integer arrays unless the full application consistently improves. Use zjson separately for many dynamic paths.",
   "miniz_oxide"=>"Measure one-shot and streaming buffers separately. Track peak RSS and level changes.",
   "unicode-normalization"=>"Match Unicode tables exactly and measure NFC/NFKC on your languages.",
   "tokio"|"rayon"=>"Measure thread count, concurrency and tail latency on representative requests.",
   "glob"|"pest"|"heck"=>"See the text review for input-specific fast paths.",
   "mimalloc"|"tikv-jemallocator"=>"Check sparse allocations and peak resident memory before replacing an allocator.",
   _=>continue,
  };
        println!("  {name} {} — {note}", versions.join(", "));
    }
    Ok(())
}
#[derive(Clone)]
struct Options {
    candidates: Vec<String>,
    bin: String,
    package: Option<String>,
    features: Option<String>,
    out: PathBuf,
    pairs: usize,
    timeout: Duration,
    offline: bool,
    args: Vec<String>,
    confirm_args: Vec<String>,
}
fn parse(input: Vec<String>, selecting: bool) -> Result<Options> {
    let mut x = Options {
        candidates: vec![],
        bin: String::new(),
        package: None,
        features: None,
        out: PathBuf::new(),
        pairs: if selecting { 10 } else { 6 },
        timeout: Duration::from_secs(60),
        offline: false,
        args: vec![],
        confirm_args: vec![],
    };
    let mut it = input.into_iter();
    while let Some(s) = it.next() {
        match s.as_str() {
            "--candidate" if selecting => x.candidates.push(it.next().ok_or("missing candidate")?),
            "--bin" => x.bin = it.next().ok_or("missing --bin value")?,
            "--features" => x.features = Some(it.next().ok_or("missing feature names")?),
            "--package" => x.package = Some(it.next().ok_or("missing package")?),
            "--out" => x.out = it.next().ok_or("missing output directory")?.into(),
            "--timeout" => {
                let seconds = it.next().ok_or("missing seconds")?.parse()?;
                if !(1..=86400).contains(&seconds) {
                    return Err("timeout must be 1 to 86400 seconds".into());
                }
                x.timeout = Duration::from_secs(seconds);
            }
            "--pairs" => x.pairs = it.next().ok_or("missing pair count")?.parse()?,
            "--confirm-arg" => x
                .confirm_args
                .push(it.next().ok_or("missing confirmation argument")?),
            "--locked" => {} // All Cargo invocations already use --locked.
            "--offline" => x.offline = true,
            "--" => {
                x.args = it.collect();
                break;
            }
            _ => return Err(format!("unknown option {s}").into()),
        }
    }
    if x.bin.is_empty() || x.out.as_os_str().is_empty() {
        return Err("provide --bin and --out".into());
    }
    if !(4..=100).contains(&x.pairs) || !x.pairs.is_multiple_of(2) {
        return Err("use an even --pairs count between 4 and 100".into());
    }
    Ok(x)
}
fn build(x: &Options, name: &str, profile: &str) -> Result<(PathBuf, Value)> {
    let dir = x.out.join(name);
    fs::create_dir(&dir)?;
    let mut cmd = cargo();
    if !profile.is_empty() {
        let path = dir.join("profile.toml");
        fs::write(&path, profile)?;
        cmd.arg("--config").arg(path);
    }
    cmd.args([
        "build",
        "--release",
        "--locked",
        "--message-format=json-render-diagnostics",
        "--target-dir",
    ])
    .arg(dir.join("build"));
    if let Some(p) = &x.package {
        cmd.arg("--package").arg(p);
    }
    if let Some(f) = &x.features {
        cmd.arg("--features").arg(f);
    }
    if x.offline {
        cmd.arg("--offline");
    }
    cmd.arg("--bin").arg(&x.bin);
    let start = Instant::now();
    let out = cmd.stderr(Stdio::inherit()).output()?;
    let ms = start.elapsed().as_millis();
    if !out.status.success() {
        return Err(format!("{name} failed to build").into());
    }
    let mut bins = vec![];
    for line in out.stdout.split(|&b| b == b'\n') {
        if let Ok(v) = serde_json::from_slice::<Value>(line) {
            if v["reason"] == "compiler-artifact"
                && v["target"]["name"] == x.bin
                && v["target"]["kind"][0] == "bin"
            {
                if let Some(path) = v["executable"].as_str() {
                    bins.push(PathBuf::from(path));
                }
            }
        }
    }
    if bins.len() != 1 {
        return Err("choose one executable with --package and --bin".into());
    }
    let bin = bins.pop().unwrap();
    let size = fs::metadata(&bin)?.len();
    println!("{name:10} {ms:>7} ms build  {size:>10} bytes");
    Ok((bin, json!({"profile":name,"build_ms":ms,"bytes":size})))
}
fn run(
    bin: &Path,
    args: &[String],
    expected: &mut Option<Vec<u8>>,
    limit: Duration,
) -> Result<u64> {
    let start = Instant::now();
    let mut child = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().ok_or("missing stdout")?;
    let (tx, rx) = std::sync::mpsc::channel();
    // A child may produce no output, close stdout early, or leave a pipe
    // inherited by a descendant. Bound both the pipe read and the exit wait.
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let result = stdout.take(1048577).read_to_end(&mut buf).map(|_| buf);
        let _ = tx.send(result);
    });
    let measured = (|| -> Result<_> {
        let buf = rx
            .recv_timeout(limit.saturating_sub(start.elapsed()))
            .map_err(|_| "workload timed out waiting for stdout")??;
        if buf.len() > 1048576 {
            return Err("stdout exceeds 1 MiB".into());
        }
        loop {
            if let Some(status) = child.try_wait()? {
                return Ok((status, buf));
            }
            if start.elapsed() >= limit {
                return Err("workload timed out waiting for exit".into());
            }
            std::thread::sleep(Duration::from_micros(100));
        }
    })();
    let (status, buf) = match measured {
        Ok(v) => v,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
    };
    let ns = start.elapsed().as_nanos() as u64;
    if !status.success() || buf.iter().all(u8::is_ascii_whitespace) {
        return Err("expected success and a nonempty result on stdout".into());
    }
    if let Some(reference) = expected {
        if *reference != buf {
            return Err("stdout changed, no recommendation".into());
        }
    } else {
        *expected = Some(buf);
    }
    Ok(ns.max(1))
}
fn measure(
    x: &Options,
    bins: [&Path; 2],
    args: &[String],
    expected: &mut Option<Vec<u8>>,
    round: usize,
) -> Result<Vec<[u64; 2]>> {
    let mut pairs = vec![];
    for i in 0..x.pairs {
        let mut t = [0; 2];
        let first = (i + round) % 2;
        for j in [first, 1 - first] {
            t[j] = run(bins[j], args, expected, x.timeout)?;
        }
        pairs.push(t);
    }
    Ok(pairs)
}
fn score(pairs: &[[u64; 2]]) -> (f64, usize) {
    let mut r: Vec<_> = pairs.iter().map(|[a, b]| *a as f64 / *b as f64).collect();
    r.sort_by(f64::total_cmp);
    (
        (r[r.len() / 2 - 1] + r[r.len() / 2]) / 2.,
        r.iter().filter(|v| **v > 1.).count(),
    )
}
fn passes(speed: f64, wins: usize, n: usize) -> bool {
    speed >= 1.03 && wins * 4 >= 3 * n
}
fn tune(mut x: Options) -> Result<()> {
    for key in [
        "CARGO_PROFILE_RELEASE_LTO",
        "CARGO_PROFILE_RELEASE_CODEGEN_UNITS",
    ] {
        if env::var_os(key).is_some() {
            return Err(format!("{key} masks the comparison. Run without this override.").into());
        }
    }
    fs::create_dir(&x.out)
        .map_err(|e| format!("--out must be a new directory under an existing parent ({e})"))?;
    x.out = fs::canonicalize(&x.out)?;
    let mut builds = vec![];
    let mut bins = vec![];
    for (name, p) in PROFILES {
        let (bin, info) = build(&x, name, p)?;
        builds.push(info);
        bins.push(bin);
    }
    let mut expected = None;
    for b in &bins {
        run(b, &x.args, &mut expected, x.timeout)?;
    }
    let mut timings = vec![];
    let mut best = 0;
    let mut peak = 1.;
    for round in 0..=3 {
        let confirm = round == 3;
        if confirm && best == 0 {
            break;
        }
        let idx = if confirm { best } else { round + 1 };
        let name = PROFILES[idx].0;
        let args = if confirm && !x.confirm_args.is_empty() {
            expected = None;
            for b in [&bins[0], &bins[idx]] {
                run(b, &x.confirm_args, &mut expected, x.timeout)?;
            }
            &x.confirm_args
        } else {
            &x.args
        };
        let pairs = measure(&x, [&bins[0], &bins[idx]], args, &mut expected, round)?;
        let (speed, wins) = score(&pairs);
        let pass = passes(speed, wins, x.pairs);
        println!(
            "{name:10} {speed:.3}x  {wins}/{} pairs faster {}",
            x.pairs,
            if confirm { "(repeat)" } else { "" }
        );
        timings.push(json!({"profile":name,"repeat":confirm,"paired_ns":pairs,"median_speedup":speed,"wins":wins,"passed":pass}));
        if confirm {
            if !pass {
                best = 0;
            }
        } else if pass && speed > peak {
            best = idx;
            peak = speed;
        }
    }
    let (winner, config) = PROFILES[best];
    let confirmed = if best == 0 {
        None
    } else {
        timings.last().and_then(|t| t["median_speedup"].as_f64())
    };
    let info = json!({"schema":1,"features":x.features,"confirmed_speedup":confirmed,"timeout_seconds":x.timeout.as_secs(),"alternate_confirmation":!x.confirm_args.is_empty(),"bin":x.bin,"package":x.package,"os":env::consts::OS,"arch":env::consts::ARCH,"builds":builds,"timings":timings,"recommended":winner});
    fs::write(
        x.out.join("results.json"),
        serde_json::to_vec_pretty(&info)?,
    )?;
    if best == 0 {
        println!("Keep the existing release profile.");
    } else {
        if let Some(r) = confirmed {
            println!(
                "Confirmation: {:+.1}% throughput, {:.1}% less elapsed time per job.",
                100. * (r - 1.),
                100. * (1. - 1. / r)
            );
        }
        let path = x.out.join("recommended.toml");
        fs::write(&path, config)?;
        println!("Recommended for this workload: {winner}. Test with cargo --config {:?} test --release --locked",path);
    }
    Ok(())
}
fn main() -> Result<()> {
    let mut a: Vec<_> = env::args().skip(1).collect();
    if a.first().map(String::as_str) == Some("zuse") {
        a.remove(0);
    }
    if matches!(
        a.first().map(String::as_str),
        Some("inspect" | "tune" | "select")
    ) && matches!(a.get(1).map(String::as_str), Some("--help" | "-h"))
    {
        println!("{HELP}");
        return Ok(());
    }
    match a.first().map(String::as_str) {
        None | Some("--help" | "help" | "-h") => {
            println!("{HELP}");
            Ok(())
        }
        Some("inspect") if a[1..].iter().all(|s| s == "--offline" || s == "--locked") => {
            inspect(a.iter().any(|s| s == "--offline"))
        }
        Some("tune") => tune(parse(a.split_off(1), false)?),
        Some("select") => select::select(parse(a.split_off(1), true)?),
        _ => Err(HELP.into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokenizer_guidance_requires_an_exact_version() {
        assert!(tokenizer_advice("0.23.2").contains("wordpiece-0232.patch"));
        assert!(tokenizer_advice("1.0.0").contains("legacy punctuation disabled"));
        for version in [
            "0.23.1",
            "0.23.20",
            "1.0.0-rc.6",
            "1.0.1",
            "1.0.1-dev.0",
            "?",
        ] {
            assert!(tokenizer_advice(version).contains("No direct version match"));
        }
    }

    #[test]
    fn decision() {
        let (s, w) = score(&[[100, 90], [100, 91], [100, 92], [100, 110]]);
        assert!(passes(s, w, 4));
        assert!(!passes(1.02, 4, 4));
        assert!(!passes(1.30, 2, 4));
    }
    #[test]
    fn arguments() {
        let p = |s: &str| parse(s.split_whitespace().map(str::to_owned).collect(), false);
        assert!(p("--bin a --out b --pairs 5").is_err());
        assert!(p("--bin a --out b --locked").is_ok());
        assert_eq!(
            p("--bin a --out b -- --out d").unwrap().args,
            ["--out", "d"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn bounded_child() {
        let mut expected = None;
        let shell = Path::new("/bin/sh");
        for script in ["exec sleep 2", "exec 1>&-; exec sleep 2"] {
            let error = run(
                shell,
                &["-c".into(), script.into()],
                &mut expected,
                Duration::from_millis(100),
            )
            .unwrap_err();
            assert!(error.to_string().contains("timed out"));
        }
        for text in ["pass", "drift"] {
            let result = run(
                shell,
                &["-c".into(), format!("echo {text}")],
                &mut expected,
                Duration::from_secs(2),
            );
            assert_eq!(result.is_ok(), text == "pass");
        }
    }
}
