"""First-batch and startup medians for selective BERT offset recovery."""
from collections import defaultdict
from pathlib import Path
from statistics import median

folder = Path(__file__).resolve().parents[1] / 'docs' / 'samples' / 'highlight'
for filename in sorted(folder.glob('cold-*.txt')):
    rows = defaultdict(lambda: defaultdict(dict))
    for line in filename.read_text().splitlines():
        r, name, token, arm, size, hits, first, init, rss = line.split()
        arm_rows = rows[name, token, size, hits][int(arm)]
        assert r not in arm_rows
        arm_rows[r] = (int(first), int(init) + int(first), int(rss))
    assert len(rows) == 4
    for case, arms in rows.items():
        assert set(arms) == {0, 1, 2} and all(len(v) == 8 for v in arms.values())
        for i, metric in enumerate(['first', 'init+first', 'peak KiB']):
            values = [median(row[i] for row in arms[k].values()) for k in range(3)]
            print(filename.name, case, metric, *values, round(median(arms[values[:2].index(min(values[:2]))][r][i] / arms[2][r][i] for r in arms[2]), 4))

for filename in sorted(folder.glob('times-*.txt')):
    rows = defaultdict(lambda: defaultdict(dict))
    for line in filename.read_text().splitlines():
        r, name, token, arm, batch, hits, _, elapsed, init, *_rest, total, rss = line.split()
        if batch == '12':
            rows[name, token][int(arm)][int(r)] = int(total)
    assert len(rows) == 7
    for case, arms in rows.items():
        assert set(arms) == set(range(4)) and all(len(a) == 8 for a in arms.values())
        best = min([0, 1], key=lambda i: median(arms[i].values()))
        speed = median(arms[best][i]/arms[3][i] for i in range(8))
        print(filename.name, case, 'lazy vs released', round(speed, 4))

for filename in sorted(folder.glob('staged-*.txt')):
    cases = defaultdict(lambda: defaultdict(dict))
    checks = {}
    for line in filename.read_text().splitlines():
        r, name, q, arm, i, hits, count, t, load, first, on, end, rss, cpu = line.split()
        key = name, q, int(i)
        assert checks.setdefault(key, (hits, count)) == (hits, count)
        trials = cases[name, q][int(arm)]
        trial = trials.setdefault(int(r), {'ready': int(load)/1e6, 'wall': int(end)/1e6,
                                          'rss': int(rss)/1024, 'cpu': int(cpu)/1000})
        assert int(i) not in trial
        trial[int(i)] = int(t)/1e6
    assert len(cases) == 6
    for case, arms in cases.items():
        assert set(arms) == {0, 1, 2, 3, 5, 6, 7}
        assert all(set(a) == set(range(8)) for a in arms.values())
        assert all(len(x) == 16 for a in arms.values() for x in a.values())
        best = min([0, 1, 7], key=lambda a: median(t['wall'] for t in arms[a].values()))
        ratio = median(arms[best][r]['wall']/arms[5][r]['wall'] for r in range(8))
        print(filename.name, case, 'concurrent vs released', best, round(ratio, 4))
        if case == ('docs', '1'):
            for arm in [best, 3, 2, 5]:
                trials = list(arms[arm].values())
                print(arm, 'batch 5', round(median(t[5]-t[4] for t in trials), 3),
                      *[round(median(t[k] for t in trials), 2)
                        for k in ['ready', 'wall', 'cpu', 'rss']])
