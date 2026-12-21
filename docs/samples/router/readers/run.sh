#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --release --locked -j 1
bin="$PWD/target/release/router-readers"
cd "../../../.."
"$bin" docs/samples/coverage/api/text8-forward.csv README.md docs/samples/pointers/plan-forward.txt zio/src/lib.rs docs/samples/coverage/api/io8-forward.csv
