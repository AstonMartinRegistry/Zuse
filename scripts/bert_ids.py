"""Recompute the warm ID benchmarks against tokenizers 1.0.0."""
import csv
from collections import defaultdict
from pathlib import Path
from statistics import geometric_mean, median

samples = Path(__file__).resolve().parents[1] / "docs/samples"
for filename in ("bert-v1.csv", "minilm-v1.csv"):
    print(filename)
    source = samples / filename
    pairs = defaultdict(dict)
    with source.open(newline="") as f:
        for row in csv.DictReader(f):
            key = int(row["order"]), row["group"], int(row["file_id"])
            trial = int(row["round"])
            assert trial not in pairs[key]
            pairs[key][trial] = int(row["released_ns"]) / int(row["development_ns"])

    assert len(pairs) == 72
    for order in (1, 2):
        totals = defaultdict(list)
        ids = set()
        for (run, group, file_id), rounds in pairs.items():
            if run == order:
                assert set(rounds) == set(range(1, 7))
                assert (3 - run, group, file_id) in pairs
                ids.add(file_id)
                ratio = median(rounds.values())
                totals[group].append(ratio)
                totals["all"].append(ratio)
        assert ids == set(range(1, 37))
        for group, count in [("locales", 20), ("wiki", 11), ("books", 5), ("all", 36)]:
            assert len(totals[group]) == count
            print(order, group, count, f"{geometric_mean(totals[group]):.4f}x")

print("bert-han.csv")
catalogs = defaultdict(dict)
checks = {}
with (samples / "bert-han.csv").open(newline="") as f:
    for row in csv.DictReader(f):
        model, source = row["model"], row["source"]
        key = model, source, int(row["order"])
        pair = int(row["round"])
        assert pair not in catalogs[key]
        catalogs[key][pair] = int(row["release_ns"]) / int(row["zuse_ns"])
        output = int(row["rows"]), int(row["tokens"]), row["id_sha256"]
        assert checks.setdefault((model, source), output) == output

assert len(catalogs) == 24
for model in ("chinese", "cased", "uncased"):
    sources = sorted(s for m, s in checks if m == model)
    assert len(sources) == 4 and sum(checks[model, s][0] for s in sources) == 2077
    for order in (1, 2):
        groups = [catalogs[model, s, order] for s in sources]
        assert all(set(g) == set(range(1, 9)) for g in groups)
        ratio = geometric_mean(median(g.values()) for g in groups)
        print(order, model, f"{ratio:.4f}x")
