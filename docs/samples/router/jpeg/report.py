"""Report recorded pairs or replay the eight individual CSV files in a directory."""
import csv
import itertools
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median


def fresh(path):
    for build, size, run in itertools.product(('main', 'confirm'), ('regular', 'tiny'), 'AB'):
        with (path / f'{build}-{size}-{run}.csv').open() as f:
            rows = list(csv.DictReader(f))
        assert len(rows) == 288
        for start in range(0, 288, 3):
            group = rows[start:start+3]
            assert [x['slot'] for x in group] == ['0', '1', '2']
            assert len({tuple(x[k] for k in ('dataset','width','height','jpeg_bytes','round')) for x in group}) == 1
            yield dict(group[0], build=build, size=size, run=run,
                       order=''.join(x['method'][0] for x in group),
                       **{x['method']: x['ns'] for x in group})


def report(rows):
    groups = defaultdict(list)
    for row in rows:
        key = tuple(row[k] for k in ('build','size','run','dataset'))
        groups[key + (int(row['width']), int(row['height']))].append(row)
    assert len(groups) == 32
    totals = defaultdict(list)
    for build, size, run, field in itertools.product(('main','confirm'), ('regular','tiny'), 'AB', ('tiles','grain')):
        dims = [(256,193),(257,193)] if size == 'regular' else [(1,1),(8,8)]
        for i, (width,height) in enumerate(dims):
            group = groups[build,size,run,field,width,height]
            assert sorted(int(x['round']) for x in group) == list(range(24))
            assert len({int(x['jpeg_bytes']) for x in group}) == 1
            for x in group:
                idx = int(x['round']) + i + 2*(field == 'grain') + 3*(run == 'B')
                assert x['order'] == ('ird','rdi','dir','dri','rid','idr')[idx % 6]
                assert min(int(x[m]) for m in ('image','rust','direct')) > 0
            for method in ('image','rust'):
                ratios = [int(x[method])/int(x['direct']) for x in group]
                totals['tiny' if size == 'tiny' else field,method].append(
                    (median(ratios), sum(v > 1 for v in ratios)))
    for (kind,method), values in totals.items():
        ratios,wins = zip(*values)
        print(kind,method,f'{min(ratios):.3f}–{max(ratios):.3f}',f'{sum(wins)}/{24*len(wins)}')


if __name__ == '__main__':
    if len(sys.argv) > 1:
        report(fresh(Path(sys.argv[1])))
    else:
        with Path(__file__).with_name('rounds.csv').open() as f:
            report(csv.DictReader(f))
