"""Lowest-median control and the matched baseline without the ASCII fast path."""
import csv
from collections import defaultdict
from pathlib import Path
from statistics import median
import sys

CONTROLS = (
    "std_ns", "guard_ns", "simd_basic_ns", "simd_compat_ns", "smooth_ns",
    "ps_basic_ns", "ps_compat_ns", "tpt_ns", "guarded_ns",
)
CASES = {
    "paths", "names", "warm_file", "invalid_start", "invalid_center", "invalid_end",
    "variable_ascii", "variable_languages", "variable_blend", "variable_boundaries",
} | {
    f"{kind}{size}" for kind in ("ascii", "unicode", "blend")
    for size in (7, 8, 15, 16, 17, 24, 31, 32, 48, 64, 128, 4096)
}


def summarize(path):
    groups = defaultdict(dict)
    with path.open() as stream:
        rows = csv.DictReader(stream)
        if not rows.fieldnames or tuple(c for c in rows.fieldnames if c.endswith("_ns")) != CONTROLS + ("zuse_ns",):
            raise ValueError("incomplete control set")
        for r in rows:
            case = groups[(r["seed"], r["case"])]
            i = int(r["round"])
            if i in case or min(int(r[c]) for c in CONTROLS + ("zuse_ns",)) <= 0:
                raise ValueError("invalid round")
            case[i] = r
    if len({seed for seed, _ in groups}) != 1 or {label for _, label in groups} != CASES:
        raise ValueError("expected all 46 datasets for one seed per file")
    for (seed, label), group in groups.items():
        if sorted(group) != list(range(1, 21)):
            raise ValueError("incomplete rounds")
        rows = group.values()
        if len({(r["fields"], r["bytes"], r["valid"], r["loops"]) for r in rows}) != 1:
            raise ValueError("case changed across rounds")
        best = min(CONTROLS, key=lambda c: median(int(r[c]) for r in rows))
        ratios = [int(r[best]) / int(r["zuse_ns"]) for r in rows]
        matched = median(int(r["guarded_ns"]) / int(r["zuse_ns"]) for r in rows)
        print(seed, label, best[:-3], f"{median(ratios):.3f}", sum(x > 1 for x in ratios), f"{matched:.3f}")


if __name__ == "__main__":
    print("seed case fastest_control speedup wins_of_20 vs_guarded")
    files = list(map(Path, sys.argv[1:])) or sorted(Path(__file__).parent.glob("[0-9]*.csv"))
    if not files:
        raise SystemExit("supply CSV paths from the generation-two benchmark")
    for path in files:
        summarize(path)
