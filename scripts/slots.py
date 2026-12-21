"""Check the cross-thread allocator comparisons against generated streams."""
from collections import defaultdict
from functools import lru_cache
from pathlib import Path
from statistics import median
import csv

data = Path(__file__).resolve().parents[1] / 'docs' / 'samples' / 'slots'


@lru_cache(None)
def expected(seed, depth, rotate):
    sizes = (1024, 2048, 4096, 8192, 12288, 16384, 8192, 12288)
    total = 0
    for i in range(40960):
        phase = i // (4*depth) if rotate else 0
        n = sizes[((i*5+seed) ^ (i//8+phase)) & 7]
        total += (i+1)*(n+1)*(1+(i*127+seed) % 255)
    return total


def check(stage):
    calibration = stage == 'calibration'
    files = [data/'calibration.csv'] if calibration else sorted(data.glob(stage+'-?.csv'))
    assert len(files) == (1 if calibration else 3)
    groups = defaultdict(lambda: defaultdict(dict))
    for path in files:
        with path.open() as stream:
            for row in csv.DictReader(stream):
                seed = int(row['seed'])
                depth = int(row.get('depth', 80))
                mode = row.get('pattern', 'fixed')
                assert int(row['digest']) == expected(seed, depth, mode == 'rotate')
                if not calibration:
                    assert row['stage'] == stage and int(row['total']) == 330301440
                    assert int(row['queued']) == depth*4*8064 and int(row['evict']) == 0
                    if row['label'].endswith('-reuse'):
                        assert int(row['after8']) == 0
                    else:
                        assert int(row['grows']) == 40960
                group = groups[depth, mode][seed]
                assert row['label'] not in group
                group[row['label']] = row
    assert len(groups) == {'calibration': 1, 'paced': 2}.get(stage, 4)
    for case, trials in sorted(groups.items()):
        assert len(trials) == 6
        tags = set(next(iter(trials.values())))
        assert len(tags) == 6
        for arms in trials.values():
            assert set(arms) == tags and len({a['cpus'] for a in arms.values()}) == 1
        for tag in tags:
            assert sorted(int(t[tag]['pos']) for t in trials.values()) == list(range(6))

        def ratio(a, b):
            samples = [int(t[b]['wall'])/int(t[a]['wall']) for t in trials.values()]
            return round(median(samples), 4), sum(x > 1 for x in samples)

        for policy in (['legacy', 'slots'] if calibration else ['drop', 'reuse']):
            for ref in ['mi', 'system']:
                print(stage, case, policy, ref, *ratio('za-'+policy, ref+'-'+policy))
        if not calibration:
            print('System reuse vs fresh', *ratio('system-reuse', 'system-drop'))


for stage in ['primary', 'confirm', 'paced', 'calibration']:
    check(stage)
