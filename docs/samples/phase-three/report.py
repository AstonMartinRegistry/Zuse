"""Compare paired rounds against the lowest-median independent control."""
import csv
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

ROOT = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow("topic,seed,case,patterns,control,ratio,wins,rounds".split(","))
for topic, count, rounds in [
    ("decimal", 7, 24), ("search", 20, 32), ("sort", 19, 28), ("utf8", 46, 20)
]:
    paths = sorted((ROOT / topic).glob("[0-9]*.csv"))
    if not paths:
        raise ValueError(topic)
    for path in paths:
        cases = defaultdict(lambda: defaultdict(dict))
        slots = defaultdict(set)
        counts = {}
        with path.open() as f:
            for r in csv.DictReader(f):
                key = r["case"], r.get("patterns", "")
                i = int(r["round"])
                row = cases[key][i]
                reps = int(r.get("reps", r.get("loops", 0)))
                if r["seed"] != path.stem or reps <= 0 or counts.setdefault((key,i), reps) != reps:
                    raise ValueError((path, key, i))
                if "method" in r:
                    times = {r["method"]: int(r["ns"])}
                    slots[key, i].add(int(r["slot"]))
                else:
                    times = {k[:-3]: int(v) for k,v in r.items() if k.endswith("_ns")}
                if row.keys() & times.keys() or min(times.values()) <= 0:
                    raise ValueError((path, key, i))
                row.update(times)
        if len(cases) != count:
            raise ValueError((path, len(cases)))
        for (case, patterns), data in cases.items():
            methods = set(next(iter(data.values())))
            if topic == "search":
                rounds = 4 * len(methods)
            first = 0 if topic in ("search", "sort") else 1
            if set(data) != set(range(first, first + rounds)):
                raise ValueError((path, case))
            for i, row in data.items():
                if set(row) != methods or (not first and slots[(case,patterns), i] != set(range(len(row)))):
                    raise ValueError((path, case, i))
            controls = sorted(methods - {"adaptive","pair_set","zuse"})
            best = min(controls, key=lambda m: median(r[m] for r in data.values()))
            candidate = "adaptive" if topic == "search" else "zuse"
            ratios = [r[best]/r[candidate] for r in data.values()]
            out.writerow([topic,path.stem,case,patterns,best,f"{median(ratios):.4f}",
                          sum(x > 1 for x in ratios),rounds])
