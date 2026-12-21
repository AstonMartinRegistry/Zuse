"""Summarize independent held-out batches, including fallback costs."""
import csv
from pathlib import Path
from statistics import median
from collections import defaultdict

cases = defaultdict(list)
for path in sorted(Path(__file__).parent.glob("[0-9]*.csv")):
    trial = defaultdict(dict)
    with path.open() as stream:
        for row in csv.DictReader(stream):
            key = row["case"], row["candidate"]
            i = int(row["round"])
            if i in trial[key] or min(int(row["base_ns"]), int(row["routed_ns"])) <= 0:
                raise ValueError(row)
            trial[key][i] = int(row["base_ns"]) / int(row["routed_ns"])
    if len(trial) != 7 or {k[0] for k in trial} != {"ascii","unicode","tiny","runs","small","full","search"}:
        raise ValueError(path)
    for (name, selected), rounds in trial.items():
        if set(rounds) != set(range(24)) or selected not in ("true", "false"):
            raise ValueError(name)
        if name in {"unicode","tiny","full"} and selected != "false":
            raise ValueError("Expected fallback")
        cases[name].append((selected == "true", median(rounds.values()), sum(x > 1 for x in rounds.values())))
if not cases:
    raise ValueError("Missing measurements")
for name, data in sorted(cases.items()):
    used, ratios, wins = zip(*data)
    print(f"{name:10} candidate {sum(used)}/{len(data)}  {min(ratios):.3f}–{max(ratios):.3f}x  wins {sum(wins)}/{24*len(data)}")
