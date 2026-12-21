#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
output=$(mktemp -d "${TMPDIR:-/tmp}/zuse-phase3.XXXXXXXX")
echo "Results in $output"
for topic in decimal search sort utf8; do
    mkdir "$output/$topic"
    (cd "$topic" && cargo test --locked --release && cargo build --locked --release)
done
run_trials() {
    local topic="$1" binary="$2" file
    shift 2
    for file in "$topic"/[0-9]*.csv; do
        local seed="${file##*/}"
        (cd "$topic" && "target/release/$binary" "${seed%.csv}" "$@") > "$output/$file"
    done
}
run_trials decimal zuse-lines-controls
run_trials search phase3-search ../../coverage/api
run_trials sort phase-three-sort
run_trials utf8 zuse-utf8-controls
python3 -B report.py "$output" > "$output/results.csv"
