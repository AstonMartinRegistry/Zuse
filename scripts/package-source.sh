#!/usr/bin/env bash
# Keep the local dependency path intact in the downloadable source bundle.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/package
archive=target/package/zuse-source.tar.gz
# The catalog links to controls throughout the checkout. Ship tracked files
# together so each comparison and its local fixtures remain reproducible.
git ls-files -z |
    COPYFILE_DISABLE=1 tar -czf "$archive" --null -T -
work="$(mktemp -d "${TMPDIR:-/tmp}/zuse-bundle.XXXXXXXX")"
echo "Checking $archive in $work"
tar -xzf "$archive" -C "$work"
cd "$work"
python3 -B scripts/router.py --catalog | cmp - optimizations.json
python3 -B scripts/test_router.py
cargo test --release --locked --all-features
