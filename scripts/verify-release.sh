#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
python3 -B scripts/audit.py
bash scripts/check.sh
bash scripts/check-typed-json.sh
cargo build --release --locked --features tuner
# Cargo normalizes path dependencies to registry versions in a .crate.
# Supply the three unpublished backends for this check only. Distribute the source bundle.
cargo package --config 'patch.crates-io.zuse-byte-lines.path="zio"' --config 'patch.crates-io.str-aggregate.path="zmap"' --locked --all-features \
    --config 'patch.crates-io.zuse-json-parser.path="zjson/parser"'
bash scripts/package-source.sh
