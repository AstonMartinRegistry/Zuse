"""Recalculate BERT ID throughput against released versions and the upstream PR from anonymized process medians."""
import csv
from collections import defaultdict
from pathlib import Path
from statistics import geometric_mean, median

samples = Path(__file__).resolve().parents[1] / "docs/samples"
for filename, baseline in [
    ("bert-v1.csv", "released_ns"),
    ("minilm-v1.csv", "released_ns"),
    ("bert-ids.csv", "released_ns"),
    ("bert-pr.csv", "upstream_ns"),
]:
    print(filename)
    source = samples / filename
    pairs = defaultdict(dict)
    with source.open(newline="") as f:
        for row in csv.DictReader(f):
            key = int(row["order"]), row["group"], int(row["file_id"])
            trial = int(row["round"])
            assert trial not in pairs[key]
            pairs[key][trial] = int(row[baseline]) / int(row["development_ns"])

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
