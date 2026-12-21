"""Geometric means and paired uncertainty for the six original workloads."""
import json, random
from pathlib import Path
from statistics import median, geometric_mean
from collections import defaultdict

root=Path(__file__).resolve().parent
names=['alloc','aosoa','classic','generics','huffman','webapp']
arms=['stock','tuned','previous','current']
rows=defaultdict(dict)
for name in names:
    data=[json.loads(s) for s in (root/'ec2'/f'{name}.jsonl').read_text().splitlines()]
    assert len(data)==48 and len({d['checksum'] for d in data})==1
    for r in data:
        assert r['workload']==name and r['cycles']>0 and r['wall_s']>0
        if name=='webapp':assert r['requests']==2000
        key=(name,r['round'])
        assert r['arm'] not in rows[key]
        rows[key][r['arm']]=r
    for i in range(12):
        assert sorted(rows[name,i])==sorted(arms)
    for arm in arms:
        assert len({rows[name,i][arm]['sha256'] for i in range(12)})==1

def summary(metric):
    rng=random.Random(30087)
    values={name:[[rows[name,i][arm][metric] for i in range(12)] for arm in arms] for name in names}
    def estimates(sample=False):
        ratios=[]
        for name in names:
            draw=rng.choices(range(12),k=12) if sample else range(12)
            a,b,c,d=[median(x[i] for i in draw) for x in values[name]]
            ratios.append((a/b,a/c,a/d,b/d,c/d))
        return ratios+[tuple(map(geometric_mean,zip(*ratios)))]
    point=estimates()
    repeats=[estimates(True) for _ in range(5000)]
    print(metric, 'tuned_vs_stock old_vs_stock current_vs_stock current_vs_tuned current_vs_old current_vs_old_95pct')
    for j,name in enumerate(names+['suite']):
        v=sorted(x[j][-1] for x in repeats)
        print(name,*[f"{r:.5f}" for r in point[j]],f"{v[125]:.5f}–{v[4874]:.5f}")

summary('wall_s')
summary('cycles')
