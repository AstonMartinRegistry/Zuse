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


def main():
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
