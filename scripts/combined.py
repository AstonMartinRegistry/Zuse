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


def http_checks(label, expected, candidate, prefix, latency_arms):
    samples = [json.loads(line) for line in (SAMPLES / f"{label}-http.jsonl").read_text().splitlines()]
    assert len(samples) == expected
    print(label, 'HTTP, median paired throughput ratios')
    for start in range(0, len(samples), 18):
        rows = samples[start:start+18]
        assert len({r['seed'] for r in rows}) == 6
        assert len({(r['mix'], r['c']) for r in rows}) == 1
        arms = {r['variant'] for r in rows}
        assert arms in ({'web-expert', 'web-compact', 'web-grouped'},
                        {'web-expert', 'web-compact', 'web-inplace'},
                        {'web-expert', 'web-hybrid', 'web-numeric'})
        pairs = {arm: [] for arm in arms if arm != candidate}
        for i in range(0, 18, 3):
            batch = rows[i:i+3]
            assert all(r['errors'] == 0 and r['requests'] == 1400 for r in batch)
            assert len({(r['seed'], r['digest']) for r in batch}) == 1
            speeds = {r['variant']: r['rps'] for r in batch}
            for arm in pairs:
                pairs[arm].append(speeds[candidate]/speeds[arm])
        print(rows[0]['mix'], rows[0]['c'], {k: round(median(v), 4) for k, v in pairs.items()})
    for arm, rows in json.loads((SAMPLES / f"{label}-cost.json").read_text()).items():
        assert len(rows) == 32
        print(arm, 'median startup ms, RSS KiB', *map(median, zip(*rows)))
    tails = json.loads((SAMPLES / f"{label}-tails.json").read_text())
    for lane in range(3):
        group = [tails[f'{prefix}-{lane}-{i}'] for i in range(4)]
        assert all(len({arm['digest'] for arm in run.values()}) == 1 for run in group)
        for arm in latency_arms:
            print(lane, arm, 'median p50/p95/p99/mean us',
                  *[round(median(run[arm][m] for run in group)/1000)
                    for m in ['p50', 'p95', 'p99', 'mean']])


if __name__ == '__main__':
    for name in ['run2.json', 'run3.json']:
        report(name, 9, ['build', 'combined', 'incremental'])
    for name in ['runpie.json', 'runpie2.json']:
        report(name, 6, ['combined', 'PIE', 'relative'])
    for name in ['selector-pie-0.json', 'selector-pie-1.json']:
        report(name, 12, ['selector static', 'selector PIE', 'relative'])
    report('tuned.json', 12, ['hand-tuned', 'combined', 'relative'])
    report('cat.json', 12, ['hand-tuned', 'compact', 'relative'])
    report('layout.json', 12, ['matched layout', 'compact', 'relative'])
    report('hyb.json', 12, ['hybrid', 'numeric', 'relative'])
    report('num.json', 12, ['hand-tuned', 'numeric', 'relative'])
    http_checks('catalog', 144, 'web-compact', 'tails',
                ['stock', 'web-expert', 'web-grouped', 'web-compact'])
    http_checks('numeric', 72, 'web-numeric', 'retry',
                ['web-expert', 'web-compact', 'web-hybrid', 'web-numeric'])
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
    cases = json.loads((SAMPLES / 'numeric-depth.json').read_text())
    assert len(cases) == 24
    for kind in ['price', 'stock', 'text', 'general', 'rare', 'categorical']:
        records = [cases[f'stress-{kind}-{i}'] for i in range(4)]
        assert all(len({r['digest'] for r in v.values()}) == 1 for v in records)
        for metric in ['mean', 'p99']:
            ratios = [median(r[arm][metric]/r['web-numeric'][metric] for r in records)
                      for arm in ['web-expert', 'web-inplace', 'web-hybrid']]
            print(kind, metric, 'numeric vs expert/in-place/hybrid', *map(lambda x: round(x, 3), ratios))
