import csv, sys
from collections import defaultdict,Counter
from statistics import median
groups = defaultdict(dict)
with open(sys.argv[1] if len(sys.argv)>1 else 'real.csv') as stream:
    reader = csv.DictReader(stream)
    real = "dataset" in reader.fieldnames
    for row in reader:
        group = groups[(row["dataset"],row["query"],int(row["hits"]),int(row["bytes"]),int(row["seed"])) if real else (int(row["width"]), int(row["query_len"]), row["hit"], int(row["seed"]))]
        key = int(row['round']),row['method']
        assert key not in group and int(row["ns"])>0
        group[key] = row
assert len(groups)==(8 if real else 16)
print(("dataset,q,hits,bytes,seed," if real else "width,q,hit,seed,")+"std_ns_row,oneshot_ns_row,reused_ns_row,std_over_oneshot,std_over_reused,oneshot_over_reused,reused_beats_std")
for key,group in sorted(groups.items()):
    methods=["str_find","memmem_find","finder_batch"]
    assert len(group)==36
    assert len({(r['rows'],r['reps'],r['checksum']) for r in group.values()})==1
    for m in methods:
        assert Counter(int(group[i,m]['slot']) for i in range(12))=={0:4,1:4,2:4}
    for i in range(12):
        assert {int(group[i,m]['slot']) for m in methods}=={0,1,2}
    def cost(r):
        return int(r["ns"])/int(r["rows"])/int(r["reps"])
    data = [[cost(group[i,m]) for i in range(12)] for m in methods]
    def ratio(i,j):
        return median(x/y for x,y in zip(data[i],data[j]))
    print(*key,*(f"{median(x):.2f}" for x in data),*(f"{ratio(i,j):.3f}" for i,j in [(0,1),(0,2),(1,2)]),sum(a>b for a,b in zip(data[0],data[2])),sep=",")
