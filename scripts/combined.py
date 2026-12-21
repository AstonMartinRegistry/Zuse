"""Recalculate suite ratios and check saved HTTP digests, using only Python 3."""
import json
from pathlib import Path
from statistics import geometric_mean, median

SAMPLES = Path(__file__).resolve().parents[1] / 'docs' / 'samples'


def report(name, rounds, labels):
    rows = json.loads((SAMPLES / name).read_text())['runs']
    assert set(rows) == {'alloc', 'aosoa', 'classic', 'generics', 'huffman', 'webapp'}
    print(name, *labels)
    for metric in ['cycles', 'wall_s', 'instructions']:
        ratios = []
        for case, samples in rows.items():
            arms = [samples[k] for k in ['base', 'inc', 'cand']]
            assert all(len(s) == rounds for s in arms)
            if case == 'webapp':
                assert all(m['requests'] == 2000 for s in arms for m in s)
            b, i, c = (median(s[metric] for s in arm) for arm in arms)
            ratios.append((b/i, b/c, i/c))
            if metric == 'cycles':
                print(case, *[round(r, 5) for r in ratios[-1]])
        print(metric, *[round(geometric_mean(col), 5) for col in zip(*ratios)])


if __name__ == '__main__':
    for name in ['run2.json', 'run3.json']:
        report(name, 9, ['build', 'combined', 'incremental'])
    for name in ['runpie.json', 'runpie2.json']:
        report(name, 6, ['combined', 'PIE', 'relative'])
    report('tuned.json', 12, ['hand-tuned', 'combined', 'relative'])
    for name in ['compare-reuse.json', 'compare-reuseB.json']:
        arms = json.loads((SAMPLES / name).read_text())['webapp']
        assert set(arms) == {'full', 'expert', 'inplace'}
        for samples in arms.values():
            assert len(samples) == 12 and all(m['requests'] == 2000 for m in samples)
        original, tuned, reuse = (median(m['cycles'] for m in arms[k])
                                  for k in ['full', 'expert', 'inplace'])
        print(name, 'reuse vs original, reuse vs tuned', round(original/reuse, 5), round(tuned/reuse, 5))
    for c in [1, 4, 8]:
        f = SAMPLES / f'requests-{c}.jsonl'
        rows = [json.loads(line) for line in f.read_text().splitlines()]
        assert len(rows) == 36 and len({r['seed'] for r in rows}) == 12
        ratios = []
        for i in range(0, 36, 3):
            batch = rows[i:i+3]
            assert len({(a['digest'], a['seed']) for a in batch}) == 1
            assert all(a['concurrency'] == c and a['requests'] == 2000 and a['errors'] == 0 for a in batch)
            speeds = {a['variant']: a['rps'] for a in batch}
            assert set(speeds) == {'tuned', 'stock', 'merged'}
            ratios.append(speeds['merged']/speeds['stock'])
        print('HTTP concurrency', c, 'paired median vs stock', round(median(ratios), 4))
