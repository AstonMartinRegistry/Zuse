"""Verify the published systems measurements from per-run records."""
from pathlib import Path
from statistics import geometric_mean, median
import json

root = Path(__file__).resolve().parent
for profile, expected in (("table", 0.978), ("native", 1.025)):
    times = {}
    order = ["stock", "table", "table", "stock"]
    if profile == "native":
        order = ["table", "stock", "stock", "table"]
    for i, method in enumerate(order, 1):
        cases = {}
        for line in (root / f"{profile}-{method}-{i}.txt").read_text().splitlines():
            if not line.startswith("TIME "):
                continue
            _, name, *fields = line.split()
            data = dict(field.split("=", 1) for field in fields)
            assert name not in cases and data["bit_identical"] == "2048/2048"
            assert int(data["ns"]) > 0 and data["samples"] == "5"
            cases[name] = int(data["ns"])
        assert len(cases) == 28
        times.setdefault(method, []).append(cases)
    names = set(cases)
    assert all(set(row) == names for runs in times.values() for row in runs)
    def elapsed(method, case):
        return median(row[case] for row in times[method])
    ratio = geometric_mean(elapsed("stock", k) / elapsed("table", k) for k in names)
    assert round(ratio, 3) == expected
    print(profile, round(ratio, 3))

for suite, count, expected in [
    ("web", 10, {"page": 1.462, "cutoff": 1.525, "report": 1.045, "quantile": 1.012}),
    ("async", 6, {"async": 0.984}),
]:
    rows = [json.loads(line) for line in (root / f"{suite}.jsonl").read_text().splitlines()]
    assert len({row["digest"] for row in rows}) == 1
    assert len(rows) == (len(expected) + 1) * count
    groups = {}
    for row in rows:
        assert row["requests"] == 2000 and row["errors"] == 0
        assert row["concurrency"] == (1 if suite == "web" else 8)
        groups.setdefault(row["variant"], []).append(row)
    assert set(groups) == set(expected) | {"control"}
    assert all(len(group) == count for group in groups.values())
    for method, target in expected.items():
        ratio = median(a["rps"] / b["rps"] for a, b in zip(groups[method], groups["control"]))
        assert round(ratio, 3) == target
        print(method, round(ratio, 3))
    if suite == "async":
        for method, target in [("control", 14.07), ("async", 1.26)]:
            samples = sorted(x for row in groups[method] for x in row["samples_us"])
            assert len(samples) == 600 and round(samples[593] / 1000, 2) == target
            print(method, "p99 ms", target)
