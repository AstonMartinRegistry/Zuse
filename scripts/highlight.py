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
