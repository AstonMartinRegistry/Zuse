#!/bin/sh
set -eu
root=${ZUSE_ROOT:-"../../../.."}
tmp=$(mktemp -d "${TMPDIR:-/tmp}/glob-control.XXXXXXXX")
archive=$(find "${CARGO_HOME:-$HOME/.cargo}/registry/cache" -name glob-0.3.4.crate | head -1)
python3 - "$archive" <<'PY'
import sys, hashlib, pathlib
assert hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest()=='e4eba85ea1d0a966a983acd07deee566e67395d2d96b6fb39e62b5a833f1eb0b'
PY
tar xf "$archive" -C "$tmp"
for p in 01-match 02-terminal; do patch -d "$tmp/glob-0.3.4" -p1 < "$root/zglob/$p.patch"; done
cat > "$tmp/Cargo.toml" <<EOF
[package]
name="control"
version="0.1.0"
edition="2024"
publish=false
[[bin]]
name="control"
path="$PWD/control.rs"
[dependencies]
glob={path="glob-0.3.4"}
EOF
cargo build --offline --release -j1 --manifest-path "$tmp/Cargo.toml"
for i in 1 2; do "$tmp/target/release/control" "$root/docs/samples/router/globs" > "${1:-control}$i.csv"; done
