"""Replay matched queue-depth controls from the recorded process samples."""
from collections import defaultdict
import csv
from itertools import permutations
from pathlib import Path
from statistics import median

folder = Path(__file__).resolve().parents[1] / 'docs' / 'samples' / 'depth'
for folder, depths in [(folder, (32, 40, 64, 80, 128, 256)), (folder/'boundary', (64, 80))]:
    print(folder.name)
    groups = defaultdict(lambda: defaultdict(dict))
    sizes = (1024, 2048, 4096, 8192, 12288, 16384, 8192, 12288)
    for path in sorted(folder.glob('*.csv')):
        with path.open() as stream:
            for row in csv.DictReader(stream):
                depth, seed = int(row['depth']), int(row['seed'])
                assert int(row['workers']) == 4 and int(row['queued']) == depth * 4 * 8064
                assert int(row['rounds']) * int(row['queued']) == int(row['total']) == 330301440
                trial = groups[depth, row['mode']][seed]
                assert row['alloc'] not in trial
                trial[row['alloc']] = row

    assert set(groups) == {(d, m) for d in depths for m in ('paced', 'unpaced')}
    for (depth, mode), trials in sorted(groups.items()):
        assert len(trials) == 6
        orders = set()
        for seed, arms in trials.items():
            orders.add(tuple(sorted(arms, key=lambda name: int(arms[name]['pos']))))
            digest = sum((i+1) * (sizes[((i*5+seed) ^ (i//8)) & 7]+1) *
                         (1+(i*127+seed) % 255) for i in range(40960))
            for row in arms.values():
                assert int(row['digest']) == digest
                assert row['cpus'] == groups[depth, 'unpaced'][seed]['za']['cpus']
                if folder.name == 'boundary':
                    assert row['cpus'] == groups[64, 'unpaced'][seed]['za']['cpus']
        assert orders == set(permutations(['mi', 'za', 'system']))
        for base in ['mi', 'system']:
            ratios = [int(t[base]['elapsed']) / int(t['za']['elapsed']) for t in trials.values()]
            print(depth, mode, base, round(median(ratios), 4), 'wins', sum(x > 1 for x in ratios))
        print('idle KiB', *[median(int(t[a]['idle']) for t in trials.values())
                             for a in ['za', 'mi', 'system']])
