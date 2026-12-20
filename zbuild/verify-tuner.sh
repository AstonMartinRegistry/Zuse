#!/usr/bin/env bash
# A dependency-free disposable project with a feature-gated binary and stable output.
set -eu
demo=$(mktemp -d)
cd "$demo"
mkdir src
cat >Cargo.toml <<'TOML'
[package]
name = "zuse-fixture"
edition = "2021"
version = "0.0.0"
[features]
workload = []
[[bin]]
name = "summary"
path = "src/main.rs"
required-features = ["workload"]
TOML
cat >src/main.rs <<'RS'
fn main() {
    let mut a: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    for i in 0..10_000_000 { a = a.rotate_left(7).wrapping_add(i); }
    println!("{a}");
}
RS
cargo generate-lockfile --offline
cargo zuse inspect --offline
cargo zuse tune --offline --bin summary --features workload --out run --confirm-arg 17 -- 5
test -s run/results.json
echo "Measurements in $demo/run/results.json"
