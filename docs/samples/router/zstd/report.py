"""Recalculate the full-frame Rust decoder comparison."""
import csv
from pathlib import Path
from statistics import geometric_mean, median

root = Path(__file__).resolve().parent
for order, run in enumerate(("forward", "reverse")):
    results = []
    with (root / (run + ".csv")).open() as f:
        rows = list(csv.DictReader(f))
    assert len(rows) == 120
    for case in ("lock", "rust", "csv", "jsonl", "svg"):
        batch = [r for r in rows if r["case"] == case]
        assert [int(r["round"]) for r in batch] == list(range(24))
        assert all(int(r["first"]) == (i % 2) ^ order for i, r in enumerate(batch))
        ratios = [int(r["ruzstd_ns"]) / int(r["zstd_ns"]) for r in batch]
        results.append(median(ratios))
        print(run, case, f"{results[-1]:.4f}x", sum(x > 1 for x in ratios), "wins")
    print(run, "geometric mean", f"{geometric_mean(results):.6f}x")
