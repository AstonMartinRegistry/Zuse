import csv
import statistics
import sys
from collections import defaultdict

for path in sys.argv[1:]:
    cases = defaultdict(list)
    with open(path) as f:
        for r in csv.DictReader(f):
            cases[r["case"], r["bytes"]].append(r)
    assert len(cases) == 14
    for key, rows in cases.items():
        assert len(rows) == 18
        print(path, *key, end=" ")
        for field in ("compat_ns", "basic_ns"):
            ratios = [int(r["std_ns"]) / int(r[field]) for r in rows]
            print(field, round(statistics.median(ratios), 3), sum(x > 1 for x in ratios), end=" ")
        print()
