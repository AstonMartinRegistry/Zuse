#!/bin/sh
set -eu
cd "$(dirname "$0")"
out=${1:-zglob}
zroot=${ZUSE_ROOT:-"../../../.."}
tmp=$(mktemp -d "${TMPDIR:-/tmp}/router-globs.XXXXXXXX")
echo "Source and manifest scratch $tmp" >&2
archive=$(find "${CARGO_HOME:-$HOME/.cargo}/registry/cache" -name glob-0.3.4.crate | head -1)
python3 - "$archive" <<'PY'
import sys, hashlib, pathlib
assert hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest()=='e4eba85ea1d0a966a983acd07deee566e67395d2d96b6fb39e62b5a833f1eb0b'
PY
tar xf "$archive" -C "$tmp"
crate="$tmp/glob-0.3.4"
for p in 01-match 02-terminal; do
 patch -d "$crate" -p1 < "$zroot/zglob/$p.patch"
done
cat > "$tmp/Cargo.toml" <<EOF
[package]
name="router-zglobs"
edition="2024"
version="0.1.0"
publish=false
[[bin]]
name="router-zglobs"
path="$PWD/src/main.rs"
[dependencies]
glob="=0.3.4"
globset="=0.4.22"
EOF
# Preserve locked versions for all unpatched dependencies.
sed 's/name = "router-globs"/name = "router-zglobs"/' Cargo.lock > "$tmp/Cargo.lock"
cargo build --offline --release -j 1 --config "patch.crates-io.glob.path='$crate'" --manifest-path "$tmp/Cargo.toml" --target-dir "$PWD/target"
for suffix in 1 2; do
 target/release/router-zglobs > "$out$suffix.csv" 2> "$out$suffix.log"
done
python3 report.py "${out}1.csv" "${out}2.csv"
