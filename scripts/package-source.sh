#!/usr/bin/env bash
# Keep the local dependency path intact in the downloadable source bundle.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/package
archive=target/package/zuse-source.tar.gz
git ls-files -z -- Cargo.toml Cargo.lock README.md AGENTS.md OPTIMIZE.md NOTICE.md \
    optimizations.json scripts/router.py scripts/recipes.py scripts/project_hints.py \
    docs/samples/phase-three 'docs/samples/coverage/api/*.csv' docs/samples/phase-two docs/samples/router/globs/paths.txt docs/samples/router/globs/held.txt \
    src tests profiles art examples/combined.rs docs/samples/combined zmap/Cargo.toml zmap/src zmap/README.md \
    docs/ROUTER.md docs/USAGE.md docs/TYPED-JSON.md zjson zio/Cargo.toml zio/src zio/README.md |
    COPYFILE_DISABLE=1 tar -czf "$archive" --null -T -
work="$(mktemp -d "${TMPDIR:-/tmp}/zuse-bundle.XXXXXXXX")"
echo "Checking $archive in $work"
tar -xzf "$archive" -C "$work"
cd "$work"
python3 -B scripts/router.py --catalog | cmp - optimizations.json
cargo test --release --locked --all-features
