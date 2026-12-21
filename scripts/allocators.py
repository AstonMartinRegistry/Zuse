"""Paired process timing and peak resident memory on Linux."""
from collections import defaultdict
import csv
from pathlib import Path
from statistics import median, geometric_mean

ROOT = Path(__file__).resolve().parents[1] / 'docs' / 'samples'


def compare(names, expected):
    cases = defaultdict(lambda: defaultdict(list))
    for name in names:
        with (ROOT / name).open() as stream:
            for case, arm, ns, minimum, reps, peak in csv.reader(stream):
                assert int(reps) == 11 and 0 < int(minimum) <= int(ns)
                cases[case][arm].append((int(ns), int(peak)))
    assert len(cases) == 9
    print(names)
    for ref in ['mimalloc', 'system']:
        if ref == 'system' and expected == 8:
            continue
        speeds = []
        for name, arms in cases.items():
            assert all(len(x) == expected for x in arms.values())
            a, b = arms[ref], arms['zalloc']
            ratios = [x[0]/y[0] for x, y in zip(a, b)]
            speeds.append(median(ratios))
            print(ref, name, round(median(ratios), 4), sum(x > 1 for x in ratios),
                  *[round(median(x[0] for x in arm)/1e6, 3) for arm in [a,b]],
                  *[round(median(x[1] for x in arm)/1024, 2) for arm in [a,b]])
        print('geomean', ref, round(geometric_mean(speeds), 4))


if __name__ == '__main__':
    compare(['v3-pairs.csv', 'v3-back.csv'], 8)
    compare(['allocator-three.csv'], 6)


def pacing(prefix, expected_keys):
    rows = defaultdict(lambda: defaultdict(dict))
    for label in 'AB':
        with (ROOT / f'{prefix}-{label}.csv').open() as stream:
            for row in csv.DictReader(stream):
                key = int(row['workers']), int(row['depth'])
                pair = (label, int(row['seed']))
                assert row['schedule'] == label
                assert row['allocator'] not in rows[key][pair]
                rows[key][pair][row['allocator']] = row
    assert set(rows) == expected_keys
    print(prefix)
    for key, batches in sorted(rows.items()):
        assert len(batches) == 6
        orders = set()
        for (_, seed), vals in batches.items():
            assert set(vals) == {'za', 'mi', 'system'}
            sizes = (1024, 2048, 4096, 8192, 12288, 16384, 8192, 12288)
            digest = sum((i+1) * (sizes[((i*5+seed) ^ (i//8)) & 7]+1) *
                         (1+(i*127+seed) % 255) for i in range(40960))
            assert int(vals['za']['digest']) == digest
            assert int(vals['za']['total']) == 330301440
            assert int(vals['za']['rounds']) * key[0] * key[1] == 40960
            assert int(vals['za']['queued']) * int(vals['za']['rounds']) == 330301440
            orders.add(tuple(sorted(vals, key=lambda a: int(vals[a]['order']))))
            for metric in ['queued', 'total', 'digest', 'rounds']:
                assert len({x[metric] for x in vals.values()}) == 1
        assert len(orders) == 6
        for metric in ['active', 'elapsed']:
            for base in ['mi', 'system']:
                ratios = [int(v[base][metric])/int(v['za'][metric]) for v in batches.values()]
                print(key, metric, 'vs', base, round(median(ratios), 4),
                      'range', round(min(ratios), 3), round(max(ratios), 3),
                      'wins', sum(r > 1 for r in ratios))
        for arm in ['za', 'mi', 'system']:
            print(key, arm, 'idle/joined KiB', *[median(int(v[arm][k]) for v in batches.values())
                                                 for k in ['idle', 'joined']])


if __name__ == '__main__':
    pacing('pace', {(4, 32), (4, 512), (8, 256)})
    pacing('steady', {(4, 512)})
