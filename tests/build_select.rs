//! Full CLI checks using a tiny, dependency-free Rust project.
#![cfg(feature = "tuner")]
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn compile_select_and_reject() {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "select-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        r#"
[workspace]
[package]
name = "check-select"
version = "0.1.0"
edition = "2021"
[features]
fast = []
slow = []
wrong = []
regress = []
"#,
    )
    .unwrap();
    fs::write(
        root.join("src/main.rs"),
        r#"
fn main() {
    let held = std::env::args().nth(1).unwrap() == "held";
    if cfg!(feature="wrong") { println!("wrong"); return; }
    let ms = if cfg!(feature="slow") || (held && cfg!(feature="regress")) { 75 }
             else if cfg!(any(feature="fast",feature="regress")) { 0 }
             else { 25 };
    std::thread::sleep(std::time::Duration::from_millis(ms));
    println!("{held}");
}
"#,
    )
    .unwrap();
    assert!(Command::new(env!("CARGO"))
        .current_dir(&root)
        .args(["generate-lockfile", "--offline"])
        .status()
        .unwrap()
        .success());
    for candidate in ["wrong", "slow", "fast", "regress"] {
        let out = Command::new(env!("CARGO_BIN_EXE_cargo-zuse"))
            .current_dir(&root)
            .args([
                "zuse",
                "select",
                "--offline",
                "--bin",
                "check-select",
                "--out",
                candidate,
                "--pairs",
                "4",
                "--candidate",
                candidate,
                "--confirm-arg",
                "held",
                "--",
                "screen",
            ])
            .output()
            .unwrap();
        let dir = root.join(candidate);
        let report = dir.join("results.json");
        if candidate == "wrong" {
            assert!(!out.status.success() && !report.exists());
            assert!(String::from_utf8_lossy(&out.stderr).contains("stdout changed"));
            continue;
        }
        assert!(out.status.success(), "{out:?}");
        let data: serde_json::Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
        assert_eq!(data["selected"], usize::from(candidate == "fast"));
        assert_eq!(
            data["timings"].as_array().unwrap().len(),
            if candidate == "slow" { 1 } else { 2 }
        );
        assert!(dir.join(data["executable"].as_str().unwrap()).is_file());
    }
}
