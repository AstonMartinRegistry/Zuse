"""Paired control time divided by combined time, one median per seed."""
import csv
from collections import defaultdict
from pathlib import Path
from statistics import median

def summarize(path):
    groups = defaultdict(dict)
    with path.open() as stream:
        for row in csv.DictReader(stream):
            key = int(row["rows"]), int(row["keys"])
            i = int(row["round"])
            if i in groups[key]:
                raise ValueError("duplicate round")
            groups[key][i] = [int(row[k]) for k in
                              ("stock_ns", "existing_ns", "combined_ns", "tuned_ns")]
    if len(groups) != 8:
        raise ValueError("incomplete suite")
    for key, rounds in groups.items():
        if sorted(rounds) != list(range(24)):
            raise ValueError("missing rounds")
        print(path.stem, *key, *(f"{median(t[j]/t[2] for t in rounds.values()):.3f}"
                                   for j in (0, 1, 3)))

if __name__ == "__main__":
    print("seed rows keys stock existing tuned")
    for path in sorted(Path(__file__).parent.glob("*.csv")):
        summarize(path)
