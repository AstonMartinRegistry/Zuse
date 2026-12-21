"""Validate the recorded crossover and bootstrap paired rounds by application."""
import json
import random
from collections import Counter
from pathlib import Path
from statistics import median, geometric_mean

root = Path(__file__).resolve().parent
names = 'alloc aosoa classic generics huffman webapp'.split()
arms = 'stock tuned disabled routed static forced'.split()
rows = {}
for name in names:
    data = [json.loads(s) for s in (root/'ec2'/f'{name}.jsonl').read_text().splitlines()]
    previous = root.parent/'refresh-b511b27'/'ec2'/f'{name}.jsonl'
    expected = json.loads(previous.read_text().splitlines()[0])['checksum']
    assert len(data) == 72
    for r in data:
        assert r['workload'] == name and r['checksum'] == expected
        assert r['cycles'] > 0 and r['wall_s'] > 0
        if name == 'webapp':
            assert r['requests'] == 2000
        key = (name, r['round'], r['arm'])
        assert key not in rows
        rows[key] = r
        assert not r['trace'] or r['arm'] == 'routed'
    for i in range(12):
        assert sorted(rows[name,i,a]['slot'] for a in arms) == list(range(6))
    for a in arms:
        assert len({rows[name,i,a]['sha256'] for i in range(12)}) == 1
        assert Counter(rows[name,i,a]['slot'] for i in range(12)) == Counter(list(range(6))*2)
    assert len({rows[name,0,a]['sha256'] for a in ('disabled','forced','routed')}) == 1
    traces = [rows[name,i,'routed']['trace'] for i in range(12)]
    decisions = Counter(s.split()[0] for batch in traces for s in batch)
    ms = median(sum(int(s.split()[1]) for s in batch) for batch in traces)/1e6
    print(name, dict(decisions), f'{ms:.3f} ms median setup')

def summarize(metric):
    rng = random.Random(30087)
    values = [[[rows[n,i,a][metric] for i in range(12)] for a in arms] for n in names]
    def calculate(resample):
        results = []
        for app in values:
            draw = rng.choices(range(12), k=12) if resample else range(12)
            m = [median(v[i] for i in draw) for v in app]
            results.append([m[0]/x for x in m] + [x/m[3] for x in m])
        return results + [list(map(geometric_mean, zip(*results)))]
    points = calculate(False)
    reps = [calculate(True) for _ in range(5000)]
    print(metric, 'vs stock', *arms, 'routed vs disabled [95%] wins')
    def interval(j, col):
        v = sorted(x[j][col] for x in reps)
        return f'{v[125]:.5f}–{v[4874]:.5f}'
    for j,n in enumerate(names+['suite']):
        wins = sum(x < y for x,y in zip(values[j][3],values[j][2])) if j < 6 else '-'
        print(n, *(f'{x:.5f}' for x in points[j][:6]), f'{points[j][8]:.5f}', interval(j,8), wins)
    for i,a in enumerate(arms):
        if a != 'routed':
            print('suite routed vs', a, f'{points[-1][6+i]:.5f}', interval(-1,6+i))

summarize('cycles')
summarize('wall_s')
