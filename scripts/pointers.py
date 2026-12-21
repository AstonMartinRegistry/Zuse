"""Replay JSON Pointer timing ratios. Requires Python 3.8 or later."""
from pathlib import Path
from statistics import geometric_mean, median

ROOT = Path(__file__).resolve().parents[1] / "docs" / "samples" / "pointers"


def report(mode, run):
    rows = {}
    for label in ["stock", "scan"]:
        for line in (ROOT / f"{mode}-{label}-{run}.txt").read_text().splitlines():
            name, op, count, index, repeats, standard, helper = line.split()
            assert mode == op and int(repeats) >= 2
            group = rows.setdefault((name, int(count), int(repeats)), {})
            series = group.setdefault(label, {})
            assert int(index) not in series
            series[int(index)] = (int(standard), int(helper))
    assert len(rows) == 18
    for sparse in (True, False):
        results = []
        for (name, count, _), group in rows.items():
            if (count == 1) != sparse:
                continue
            assert set(group) == {"stock", "scan"}
            assert all(set(s) == set(range(1, 9)) for s in group.values())
            a, b, c, d = (median(t[i] for t in group[k].values())
                          for k in ["stock", "scan"] for i in [0, 1])
            results.append([a/b, a/c, a/d, b/d])
        assert len(results) == 9
        print(mode, run, "one" if sparse else "many",
              *[round(geometric_mean(x), 4) for x in zip(*results)])


if __name__ == "__main__":
    print("operation run paths helper parser combined combined_over_helper")
    for operation in ["read", "edit"]:
        for repeat in [0, 1]:
            report(operation, repeat)
