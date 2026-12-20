#!/usr/bin/env bash
set -eu
bash scripts/check.sh
cargo build --release --locked --features tuner
cargo package --locked --allow-dirty --all-features
