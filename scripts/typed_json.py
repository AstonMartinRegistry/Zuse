"""Recalculate typed JSON comparisons from fresh-process timings in nanoseconds."""
import json
from pathlib import Path
from statistics import median

BASE = Path(__file__).resolve().parents[1] / "docs" / "samples" / "typed"


def load(name):
    return json.loads((BASE / (name + ".json")).read_text(encoding="utf-8"))


def paired(a, b):
    assert len(a) == len(b)
    values = [x / y for x, y in zip(a, b)]
    return f"{median(values):.5f}x ({sum(x > 1 for x in values)}/{len(values)})"


def summarize(label, data, orders=6):
    times = {}
    for name, series in data.items():
        assert len(series) == orders
        assert all(len(row) == 3 and min(row) > 0 for row in series)
        times[name] = [median(row) for row in series]
    us = " ".join(f"{name}={median(t)/1000:.2f}" for name, t in times.items())
    print(label, "us", us)
    for ref, method in [("stock", "patch"), ("stock", "inline"), ("stock", "joint"),
                        ("patch", "joint"), ("inline", "joint")]:
        if method in times and ref in times:
            print(" ", method, "vs", ref, paired(times[ref], times[method]))


def alternatives(path):
    import csv
    samples = {}
    with path.open() as f:
        for method, i, reps, ns in csv.reader(f):
            values = samples.setdefault(method, {})
            assert int(i) not in values and int(reps) == 8
            values[int(i)] = int(ns) / int(reps)
    assert set(samples) == {"stock", "joint", "simd_fresh", "simd_reuse", "simd_ready"}
    for method, values in sorted(samples.items()):
        assert set(values) == set(range(1, 25))
        if method == "joint":
            print(path.name, method, f"{median(values.values())/1000:.2f} us")
            continue
        ratios = [t / samples["joint"][i] for i, t in values.items()]
        print(path.name, method, f"{median(values.values())/1000:.2f} us",
              f"joint vs control {median(ratios):.4f}x", sum(r > 1 for r in ratios), "wins")


def holdout():
    """Each value is a process median for eight parses in nanoseconds."""
    import csv
    groups = {}
    with (BASE / "holdout.csv").open(newline="") as f:
        for run, name, i, first, stock, patched in list(csv.reader(f))[1:]:
            i = int(i)
            assert run in ("A", "B", "C", "D")
            assert first == ("stock", "patched")[(i % 2) ^ int(run in ("B", "D"))]
            pairs = groups.setdefault((run, name), {})
            assert i not in pairs and min(int(stock), int(patched)) > 0
            pairs[i] = int(stock), int(patched)
    inputs = {name for run, name in groups if run == "A"}
    assert len(inputs) == 9
    assert set(groups) == {(r, name) for r in "AB" for name in inputs} | {
        ("C", "integer-array"), ("D", "integer-array")
    }
    for (run, name), pairs in sorted(groups.items()):
        assert set(pairs) == set(range(16))
        stock, patched = zip(*pairs.values())
        print("holdout", run, name, paired(stock, patched))


def feature():
    """Compare the two release executables using the public feature API."""
    import csv
    results = {}
    with (BASE / "feature.csv").open(newline="") as f:
        rows = csv.reader(f)
        next(rows)
        for run, pair, first, method, warmup, *samples in rows:
            pair = int(pair)
            assert run in ("A", "B") and first == ("stock", "candidate")[pair % 2 ^ (run == "B")]
            assert int(warmup) > 0 and len(samples) == 5 and min(map(int, samples)) > 0
            record = results.setdefault((run, pair), {})
            assert method not in record and (record or method == first)
            record[method] = median(map(int, samples)) / 8
    assert set(results) == {(r, i) for r in "AB" for i in range(24)}
    for run in "AB":
        times = [results[run, i] for i in range(24)]
        print("zjson-parse", run, paired([t["stock"] for t in times],
                                       [t["candidate"] for t in times]))


def integer_arrays():
    import csv
    from itertools import permutations

    variants = ("stock", "scanner", "patched", "feature")
    orders = list(permutations(variants))
    groups = {(r, app): [{} for _ in orders] for r in "AB" for app in ("multi", "numeric")}
    with (BASE / "integer-arrays.csv").open(newline="") as f:
        rows = csv.reader(f)
        next(rows)
        for run, app, i, pos, variant, warmup, *samples in rows:
            i, pos = int(i), int(pos)
            assert 0 <= i < len(orders) and 0 <= pos < len(variants)
            assert variant == orders[i if run == "A" else -1-i][pos]
            assert int(warmup) > 0 and len(samples) == 5 and min(map(int, samples)) > 0
            record = groups[run, app][i]
            assert variant not in record
            record[variant] = median(map(int, samples)) / 8
    for (run, app), records in groups.items():
        assert all(len(r) == len(variants) for r in records)
        stock = [r["stock"] for r in records]
        for variant in variants[1:]:
            print("integer arrays", run, app, variant, paired(stock, [r[variant] for r in records]))


def main():
    integer_arrays()
    feature()
    holdout()
    old = load("replay")
    assert len(old) == 7
    for i, (stock, patch) in enumerate(old):
        summarize(f"original-{i}", dict(stock=stock, patch=patch))
    names = ("stock", "patch", "joint")
    pooled = {k: [] for k in names}
    trials = load("candidate")
    assert len(trials) == 3
    for i, trial in enumerate(trials, 1):
        assert len(trial) == 3
        summarize(f"matched-{i}", dict(zip(names, trial)))
        for k, rows in zip(names, trial):
            pooled[k].extend(rows)
    summarize("matched-pooled", pooled, 18)
    for profile, runs in load("independent").items():
        assert len(runs) == 2
        for i, run in enumerate(runs):
            assert set(run) == {"stock", "patch", "inline", "joint"}
            summarize(f"{profile}-{i}", run, 24)
    for order in ("A", "B"):
        alternatives(BASE / f"control-{order}.csv")
    for batch in load("controls"):
        for name, trial in batch.items():
            summarize(name, dict(zip(names, trial)))


if __name__ == "__main__":
    main()
