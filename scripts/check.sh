#!/usr/bin/env bash
# Run from any directory. Linux is required only for the allocator.
set -eu
cd "$(dirname "$0")/.."
cargo test --locked --release --all-features
cargo test --locked --release --manifest-path zhuff/Cargo.toml --lib
cargo test --locked --release --manifest-path zray/Cargo.toml --lib
if [ "$(uname -s)" = Linux ]; then
  cargo check --locked --release --manifest-path zalloc/Cargo.toml --all-targets --features bench
fi
cargo test --locked --release --manifest-path zmap/Cargo.toml
cargo test --locked --release --manifest-path zio/Cargo.toml
