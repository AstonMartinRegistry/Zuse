#!/usr/bin/env bash
# Exercise a disposable, patched serde_json against the published crate.
# Requires Git, Cargo, Python 3 and a cached serde_json 1.0.157 crate archive.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
if [[ $# -gt 0 ]]; then
    archive="$1"
else
    candidates=("${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/serde_json-1.0.157.crate)
    archive="${candidates[0]}"
fi
if [[ ! -f "$archive" ]]; then
    echo 'Run cargo fetch --locked in Zuse or pass the serde_json 1.0.157 .crate file.' >&2
    exit 1
fi
verify() {
    python3 - "$1" "$2" <<'PY'
import hashlib, pathlib, sys
path = pathlib.Path(sys.argv[1])
if hashlib.sha256(path.read_bytes()).hexdigest() != sys.argv[2]:
    raise SystemExit(f"Unexpected SHA-256 for {path}")
PY
}
verify "$archive" debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc
work="$(mktemp -d "${TMPDIR:-/tmp}/zuse-json.XXXXXXXX")"
echo "Test files retained in $work"
tar -xzf "$archive" -C "$work"
cd "$work/serde_json-1.0.157"
git apply "$root/zjson/strings.patch"
git apply "$root/zjson/inline.patch"
verify src/read.rs 0d5cda5bd58ae97ffad9ec87a6fa1647ee8f43c2a439216d23a4e9d010ad7556
# Test the same upstream source that ships behind the optional feature.
diff -r src "$root/zjson/parser/src"
for file in build.rs LICENSE-MIT LICENSE-APACHE; do
    cmp "$file" "$root/zjson/parser/$file"
done
export CARGO_TARGET_DIR="$work/target" CARGO_INCREMENTAL=0
export CARGO_PROFILE_TEST_DEBUG=0
if [[ ${ZUSE_JSON_MIRI:-0} == 1 ]]; then
    mkdir "$work/miri"
    cd "$work/miri"
    ln -s "$root/docs/samples/typed/miri.rs" main.rs
    cat > Cargo.toml <<'TOML'
[package]
name = "scanner-miri"
version = "0.0.0"
edition = "2021"
publish = false

[dependencies]
serde_json = { path = "../serde_json-1.0.157" }

[[bin]]
name = "scanner-miri"
path = "main.rs"
TOML
    MIRIFLAGS="-Zmiri-strict-provenance" cargo +nightly miri run
    exit 0
fi
cargo test --locked --tests
cargo test --locked --doc
cargo test --locked --tests --all-features
cargo check --locked --lib --no-default-features --features alloc

mkdir "$work/stream"
cd "$work/stream"
ln -s "$root/docs/samples/typed/stream.rs" stream.rs
cat > Cargo.toml <<'TOML'
[package]
name = "typed-stream-parity"
edition = "2021"
version = "0.0.0"
publish = false

[dependencies]
stock = { package = "serde_json", version = "=1.0.157", features = ["raw_value"] }
patched = { package = "serde_json", path = "../serde_json-1.0.157", features = ["raw_value"] }
serde = { version = "1", features = ["derive"] }

[features]
extended = [
    "stock/preserve_order", "patched/preserve_order",
    "stock/arbitrary_precision", "patched/arbitrary_precision",
    "stock/float_roundtrip", "patched/float_roundtrip",
    "stock/unbounded_depth", "patched/unbounded_depth",
]

[[bin]]
name = "stream"
path = "stream.rs"
TOML
cargo run --release
cargo run --release --locked --features extended
