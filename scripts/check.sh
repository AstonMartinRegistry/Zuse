#!/usr/bin/env bash
# Run from any directory. Linux is required only for the allocator.
set -eu
cd "$(dirname "$0")/.."
python3 -B scripts/test_router.py
python3 -B docs/samples/routing/report.py
python3 -B docs/samples/phase-three/report.py | cmp - docs/samples/phase-three/results.csv
python3 -B docs/samples/phase-three/report.py docs/samples/phase-three/repeat | cmp - docs/samples/phase-three/repeat/results.csv
cargo test --locked --release --no-default-features
cargo test --locked --release --features zjson-parse
cargo test --locked --release --features zjson-parse,zjson --test typed_json
cargo test --locked --release --features zjson,serde_json/preserve_order --test check_pointer
cargo test --locked --release --features phase3 --test routing
cargo test --locked --release --all-features
cargo test --locked --release --manifest-path zhuff/Cargo.toml --lib
cargo test --locked --release --manifest-path zray/Cargo.toml --lib
if [ "$(uname -s)" = Linux ]; then
  cargo check --locked --release --manifest-path zalloc/Cargo.toml --all-targets --features bench
fi
cargo test --locked --release --manifest-path zmap/Cargo.toml
cargo test --locked --release --manifest-path zio/Cargo.toml
