"""Build routing priorities from paired reports. Never execute target code."""
from collections import defaultdict
import csv
from functools import lru_cache
from math import isfinite
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "docs/samples/phase-three"
TOPICS = {
    "sort": ("Sorting · Clustered byte rows", "append_sorted_bytes"),
    "utf8": ("Text · Short ASCII validation", "verify_field"),
    "decimal": ("Text · Decimal lines with LF", "append_u32_lines"),
    "search": ("Text · Reusable boolean dictionary", "AdaptiveSet"),
}
CONTROLS = {
    "aho": "aho-corasick", "packed": "aho-corasick packed",
    "daachorse": "daachorse", "delimiter": "memchr delimiter scan",
    "finders": "memchr Finder list", "itoap": "itoap",
    "smooth": "smoothutf8", "guarded": "Zuse guarded UTF-8 control",
    "guard": "Rust ASCII guard", "ps_basic": "ps-simdutf8 basic",
    "ps_compat": "ps-simdutf8 compat", "tpt": "tpt-simd-text",
    "simd_basic": "simdutf8 basic", "simd_compat": "simdutf8 compat",
    "tessera": "tessera-order", "voracious": "voracious_radix_sort",
    "blazing": "blazing-radix",
}


@lru_cache(maxsize=1)
def profiles(root=ROOT):
    groups = defaultdict(dict)
    for run in ("", "repeat"):
        with (root / run / "results.csv").open(encoding="utf8") as f:
            for r in csv.DictReader(f):
                topic = r["topic"]
                key = topic + "/" + r["case"]
                if r["patterns"]:
                    key += "/" + r["patterns"]
                sample = run, int(r["seed"])
                ratio, wins, rounds = float(r["ratio"]), int(r["wins"]), int(r["rounds"])
                if (topic not in TOPICS or sample in groups[key] or not isfinite(ratio)
                        or ratio <= 0 or not 0 <= wins <= rounds or rounds < 6):
                    raise ValueError(f"Invalid measurement for {key}")
                groups[key][sample] = (ratio, wins, rounds, CONTROLS[r["control"]])
    results = {}
    for key, samples in sorted(groups.items()):
        seeds = {seed for _, seed in samples}
        if len(seeds) != 3 or len(samples) != 6:
            raise ValueError(f"Incomplete paired evidence for {key}")
        topic = key.split("/")[0]
        name, api = TOPICS[topic]
        passed = sum(r >= 1.03 and 4*w >= 3*n for r,w,n,_ in samples.values())
        ratios = [s[0] for s in samples.values()]
        results[key] = dict(workload=name, candidate="zuse::phase3::" + api,
                            runtime="zuse::routing::" + topic, feature="phase3",
                            action="benchmark_candidate" if passed == 6 else "prefer_control",
                            controls=sorted({s[3] for s in samples.values()}),
                            passed=passed, runs=len(samples), range=[min(ratios), max(ratios)])
    if len(results) != 92:
        raise ValueError("Unexpected routing evidence coverage")
    return results
