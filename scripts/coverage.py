"""Recalculate supplemental timings from the recorded samples using only Python."""
import csv
from collections import defaultdict
from pathlib import Path
from statistics import median

DATA = Path(__file__).resolve().parents[1] / "docs" / "samples" / "coverage"


def rows(path):
    with path.open(newline="", encoding="utf-8") as f:
        yield from csv.reader(f)


def report(label, samples, expected, start=0):
    assert len(samples) == expected, label
    for key, pairs in sorted(samples.items()):
        assert sorted(i for i, _ in pairs) == list(range(start, start + 12)), key
        values = [v for _, v in pairs]
        assert min(values) > 0
        print(label, key, f"{median(values):.4f}")


def patches():
    for prefix, count in [("", 80), ("extra-", 24)]:
        for order in ("A", "B"):
            tag = prefix + order
            samples = defaultdict(list)
            for key, i, reps, a, b in rows(DATA / (tag + ".csv")):
                assert int(reps) > 0
                samples[key].append((int(i), int(a) / int(b)))
            report(tag + " control/patch", samples, count)


def components():
    for seed in ("17723", "83129"):
        samples = defaultdict(list)
        for key, n, i, reps, std, mirror, patch in rows(DATA / f"near-{seed}.csv"):
            assert int(reps) > 0
            for name, ref in [("std", std), ("mirror", mirror)]:
                samples[f"{key}/{n}/{name}"].append((int(i), int(ref) / int(patch)))
        report(seed + " control/hook", samples, 98, 2)
        for mode in ("zalloc", "guarded"):
            samples = defaultdict(list)
            for key, i, reps, ns in rows(DATA / f"{mode}-{seed}.csv"):
                samples[key].append((int(i), int(ns) / int(reps)))
            report(f"{mode} {seed} ns/call", samples, 7, 1)
    edits = defaultdict(list)
    for i, first, stock, patch in rows(DATA / "incremental.csv"):
        if int(i) >= 0:
            assert first in ("twin", "pair")
            edits["OCI"].append((int(i), int(stock) / int(patch)))
    report("incremental stock/patch", edits, 1)
    print("faster edits", sum(v > 1 for _, v in edits["OCI"]))


def apis():
    times = defaultdict(list)
    cases = set()
    files = sorted((DATA / "api").glob("*.csv"))
    assert len(files) == 24
    for path in files:
        driver, order = path.stem.split("-")
        seen = set()
        for case, method, i, ns in rows(path):
            row = (case, method, int(i))
            assert row not in seen and int(ns) > 0
            seen.add(row)
            cases.add((driver, case))
            times[driver, case, method].append(int(ns))
        if order == "forward":
            forward = seen
        else:
            assert order == "reverse" and forward == seen
    assert len(cases) == 248 and sum(map(len, times.values())) == 28532
    for key, values in sorted(times.items()):
        print(*key, f"{median(values) / 1000:.3f} us", len(values), "samples")


if __name__ == "__main__":
    patches()
    components()
    apis()
