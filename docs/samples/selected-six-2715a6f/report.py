"""Validate the recorded crossover and bootstrap paired rounds by application."""
import json
import random
from collections import Counter
from pathlib import Path
from statistics import median, geometric_mean

root = Path(__file__).resolve().parent
names = 'alloc aosoa classic generics huffman webapp'.split()
arms = 'stock static forced direct reuse selected'.split()
rows = {}
for name in names:
    data = [json.loads(s) for s in (root/'ec2'/f'{name}.jsonl').read_text().splitlines()]
    previous = root.parent/'refresh-b511b27'/'ec2'/f'{name}.jsonl'
    reference = next(r for r in map(json.loads, previous.read_text().splitlines()) if r['arm'] == 'stock')
    expected = reference['checksum']
    assert len(data) == 72
    for r in data:
        assert r['workload'] == name and r['checksum'] == expected
        assert r['cycles'] > 0 and r['wall_s'] > 0
        if name == 'webapp':
            assert r['requests'] == 2000
        key = (name, r['round'], r['arm'])
        assert key not in rows
        rows[key] = r
    for i in range(12):
        assert sorted(rows[name,i,a]['slot'] for a in arms) == list(range(6))
    for a in arms:
        assert len({rows[name,i,a]['sha256'] for i in range(12)}) == 1
        assert Counter(rows[name,i,a]['slot'] for i in range(12)) == Counter(list(range(6))*2)

    assert rows[name,0,'stock']['sha256'] == reference['sha256']
    if name != 'alloc':
        assert rows[name,0,'reuse']['sha256'] == rows[name,0,'direct']['sha256']
    if name in ('aosoa', 'generics'):
        assert len({rows[name,0,a]['sha256'] for a in arms[1:]}) == 1
    choice = 'static'
    if name not in ['aosoa', 'generics']:
        pick = json.loads((root/f'pick-{name}'/'results.json').read_text())
        assert pick['policy'] == 'paired-v2'
        assert [t['candidate'] for t in pick['timings'] if t['stage']=='screen'] == ([1, 2] if name=='alloc' else [1])
        choice = pick['features'] or 'static'
        assert choice in ('static', 'direct', 'reuse')
        best, peak = 0, 1
        for t in pick['timings']:
            pairs = t['paired_ns']
            speed = median(a/b for a,b in pairs)
            wins = sum(a>b for a,b in pairs)
            consistent = all(sum(a/b >= 1.0025 for a,b in pairs[k::2]) >= 3 for k in (0,1))
            passed = (speed >= 1.03 and wins >= 8) or (speed >= 1.005 and wins >= 9 and consistent)
            assert len(pairs) == 10 and passed == t['passed'] and wins == t['wins']
            assert abs(speed-t['median_speedup']) < 1e-8
            if t['stage'] == 'screen':
                if passed and speed > peak:
                    best, peak = t['candidate'], speed
            else:
                assert t == pick['timings'][-1] and t['stage'] == 'confirm'
                assert best == t['candidate']
                if not passed:
                    best = 0
            print(name, pick['builds'][t['candidate']]['features'], t['stage'], f'{speed:.4f}', wins)
        assert not best or pick['timings'][-1]['stage'] == 'confirm'
        assert pick['selected'] == best and choice == (pick['builds'][best]['features'] or 'static')
    for i in range(12):
        assert rows[name,i,'selected']['sha256'] == rows[name,i,choice]['sha256']
        assert all(rows[name,i,a]['choice'] == choice for a in arms)
    print(name, 'selected', choice)

def summarize(metric):
    rng = random.Random(30087)
    values = [[[rows[n,i,a][metric] for i in range(12)] for a in arms] for n in names]
    def calculate(resample):
        results = []
        for app in values:
            draw = rng.choices(range(12), k=12) if resample else range(12)
            m = [median(v[i] for i in draw) for v in app]
            results.append([m[0]/x for x in m] + [x/m[5] for x in m] + [m[2]/m[3], m[3]/m[4], m[2]/m[4]])
        return results + [list(map(geometric_mean, zip(*results)))]
    points = calculate(False)
    reps = [calculate(True) for _ in range(5000)]
    print(metric, 'vs stock', *arms, 'selected vs forced [95%] wins')
    def interval(j, col):
        v = sorted(x[j][col] for x in reps)
        return f'{v[125]:.5f}–{v[4874]:.5f}'
    for j,n in enumerate(names+['suite']):
        wins = sum(x < y for x,y in zip(values[j][5],values[j][2])) if j < 6 else '-'
        print(n, *(f'{x:.5f}' for x in points[j][:6]), f'{points[j][8]:.5f}', interval(j,8), wins)
    for col, label in enumerate(['direct vs forced', 'reuse vs direct', 'reuse vs forced'], 12):
        for j in [0, -1]:
            print('alloc' if j == 0 else 'suite', label, f'{points[j][col]:.5f}', interval(j,col))
    for i,a in enumerate(arms):
        if a != 'selected':
            print('suite selected vs', a, f'{points[-1][6+i]:.5f}', interval(-1,6+i))

summarize('cycles')
summarize('wall_s')
