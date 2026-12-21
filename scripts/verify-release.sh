#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
bash scripts/check.sh
cargo build --release --locked --features tuner
# Cargo normalizes path dependencies to registry versions in a .crate.
# Supply the unpublished backend for this check only. Distribute the source bundle.
cargo package --config 'patch.crates-io.zuse-byte-lines.path="zio"' --locked --allow-dirty --all-features \
    --config 'patch.crates-io.zuse-json-parser.path="zjson/parser"'
bash scripts/package-source.sh
