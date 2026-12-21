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


def prepared_paths(order):
    """Compare one-off lookups with preparing the same paths once per batch."""
    documents = ("apache_builds", "github_events", "google_maps_api_response")
    rows = {}
    for line in (ROOT / f"plan-{order}.txt").read_text().splitlines():
        name, count, batch, trial, method, elapsed = line.split()
        if name not in documents:
            continue
        key = name, int(count), int(batch), int(trial), int(method)
        assert key not in rows and int(elapsed) > 0
        rows[key] = int(elapsed)
    assert len(rows) == len(documents) * 5 * 3 * 8 * 4
    for count in (1, 8, 32, 128, 512):
        for batch in (1, 4, 16):
            ratios = []
            for control in (0, 2, 3):
                values = []
                for name in documents:
                    pairs = [rows[name, count, batch, i, control]
                             / rows[name, count, batch, i, 1] for i in range(8)]
                    values.append(median(pairs))
                ratios.append(geometric_mean(values))
            print(order, count, batch, *(round(v, 4) for v in ratios))


def packaged(profile, order):
    rows = {}
    for parser in ("stock", "patch"):
        path = ROOT / f"{profile}-{order}-{parser}.txt"
        for line in path.read_text().splitlines():
            name, op, n, trial, reps, standard, helper = line.split()
            assert op in ("read", "edit") and min(int(reps), int(n), int(standard), int(helper)) > 0
            group = rows.setdefault((name, op, int(n), int(reps)), {})
            arm = group.setdefault(parser, {})
            assert int(trial) not in arm
            arm[int(trial)] = (int(standard), int(helper))
    assert len(rows) == 36
    for op in ("read", "edit"):
        for many in (False, True):
            samples = {}
            for (name, mode, count, reps), group in rows.items():
                if op != mode or (count > 1) != many:
                    continue
                assert name not in samples and set(group) == {"stock", "patch"}
                assert all(set(v) == set(range(1, 9)) for v in group.values())
                samples[name] = [median(v[i] for v in group[k].values()) / reps
                                 for k in ("stock", "patch") for i in (0, 1)]
            assert len(samples) == 9
            ratios = [geometric_mean(a[0] / a[i] for a in samples.values()) for i in (1, 2, 3)]
            ms = [sum(col) / 1e6 for col in zip(*samples.values())]
            print(profile, order, op, "many" if many else "one",
                  *(round(v, 4) for v in ratios + ms))
            if many:
                for name, (a, b, c, d) in sorted(samples.items()):
                    print(name, *(round(v, 4) for v in (a / b, a / c, a / d)))


if __name__ == "__main__":
    print("operation run paths helper parser combined combined_over_helper")
    for operation in ["read", "edit"]:
        for repeat in [0, 1]:
            report(operation, repeat)
    print("order paths documents helper_vs_stock helper_vs_setup helper_vs_warm")
    for order in ("forward", "reverse"):
        prepared_paths(order)
    print("profile order operation paths helper parser combined stock_ms helper_ms parser_ms combined_ms")
    for profile in ("matched", "unit"):
        for order in ("forward", "reverse"):
            packaged(profile, order)
