import sys,csv
from collections import defaultdict, Counter
from statistics import median
groups=defaultdict(dict)
with open(sys.argv[1] if len(sys.argv)>1 else 'repeat.csv') as f:
    for r in csv.DictReader(f):
        g=groups[r['split'], int(r['patterns']), int(r['rows']), int(r['hits'])]
        key=(r["method"],int(r['round']))
        assert key not in g
        assert int(r['checksum'])==int(r["hits"])*int(r["reps"])
        assert int(r['ns'])>0
        g[key]=r
assert len(groups)==6
print('split,patterns,rows,hits,mode,finder_us,ac_us,finder_over_ac,ac_wins')
for k,g in sorted(groups.items()):
    assert len(g)==48
    for mode in ['reuse','setup']:
        times=[]
        for method in ['finder','ac']:
            rows=[g[method+'_'+mode,i] for i in range(12)]
            assert Counter(int(x['slot']) for x in rows)=={i:3 for i in range(4)}
            times.append([int(x['ns'])/int(x["reps"])/1000 for x in rows])
        ratios=[f/a for f,a in zip(*times)]
        print(*k,mode,*(round(median(x),3) for x in times+[ratios]),sum(r>1 for r in ratios),sep=',')
