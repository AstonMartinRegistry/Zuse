"""Recalculate paired ratios and the separate six-application score."""
from collections import defaultdict
from pathlib import Path
from math import prod, ceil
from statistics import median
import csv, json

root=Path(__file__).resolve().parent

def span(xs):
    return f"{min(xs):.3f}–{max(xs):.3f}"

def telemetry(folder):
    files=sorted((root/folder).glob("*.csv"))
    if len(files)!=5:
        raise ValueError(f"Expected five trials in {folder}")
    by_shape=defaultdict(list)
    for file in files:
        groups=defaultdict(list)
        for r in csv.DictReader(file.open()):
            assert r["seed"]==file.stem
            groups[r["shape"]].append(r)
        assert set(groups)=={"regular","mixed","shift","random","wide"}
        for shape,rows in groups.items():
            assert [int(x["round"]) for x in rows]==list(range(30))
            def ratio(a,b):
                return median(int(x[a+"_ns"])/int(x[b+"_ns"]) for x in rows)
            savings=median(int(x["tuned_ns"])-int(x["adaptive_ns"]) for x in rows)
            setup=int(rows[0]["setup_ns"])
            by_shape[shape].append((ratio("stock","adaptive"),ratio("tuned","adaptive"),
               ratio("tuned","combined"),ratio("tuned","routes"),
               sum(int(x["adaptive_ns"])<int(x["tuned_ns"]) for x in rows),
               setup/1e6,ceil(setup/savings) if savings>0 else None,
               ''.join(rows[0][k][0] for k in ["sort","utf8","search","decimal","guard"])))
    print(folder,"adaptive vs stock / adaptive vs tuned / combined vs tuned / routes vs tuned / adaptive wins over tuned / decisions")
    for shape,metrics in by_shape.items():
        a,b,c,d,w,s,n,decisions=zip(*metrics)
        print(shape,span(a),span(b),span(c),span(d),sum(w),"/150",*decisions)
        if shape=="regular":
            print("Setup ms",span(s),"batches to amortize",n)

def suite():
    metrics=("wall_s","cycles")
    arms=("stock","tuned","previous","current")
    all_ratios=defaultdict(list)
    print("Workload | wall, cycles for tuned, previous and current vs stock | current vs previous paired wins")
    for name in ("alloc","aosoa","classic","generics","huffman","webapp"):
        rows=[json.loads(s) for s in (root/"ec2"/(name+".jsonl")).read_text().splitlines()]
        assert len(rows)==48 and len({r["checksum"] for r in rows})==1
        assert all(r["workload"]==name for r in rows)
        if name=="webapp":assert all(r["requests"]==2000 for r in rows)
        data={arm:sorted((x for x in rows if x["arm"]==arm),key=lambda x:x["round"]) for arm in arms}
        for vals in data.values():
            assert [x["round"] for x in vals]==list(range(12))
            assert len({x["sha256"] for x in vals})==1
        out=[]
        for arm in arms[1:]:
            for m in metrics:
                v=median(r[m] for r in data["stock"])/median(r[m] for r in data[arm])
                all_ratios[arm,m].append(v)
                out.append(f"{v:.4f}")
        print(name,*out,*[sum(x[m]<y[m] for x,y in zip(data["current"],data["previous"])) for m in metrics])
    geo={k:prod(v)**(1/6) for k,v in all_ratios.items()}
    print("Geomean",*(f"{v:.5f}" for v in geo.values()))
    for arm in ("tuned","previous"):
        print("current vs",arm,*(f"{geo['current',m]/geo[arm,m]:.5f}" for m in metrics))

def individual():
    groups=defaultdict(list)
    for f in sorted((root/"routing").glob("*.csv")):
        data=defaultdict(list)
        for r in csv.DictReader(f.open()):
            data[r["case"]].append(r)
        assert set(data)=={"runs","ascii","search","small","tiny","unicode","full"}
        for case, trials in data.items():
            assert [int(r["round"]) for r in trials]==list(range(24))
            ratios=[int(r["base_ns"])/int(r["routed_ns"]) for r in trials]
            groups[case].append((median(ratios),sum(v>1 for v in ratios),trials[0]["candidate"]=="true"))
    print("Single route / vs control / wins / selected")
    for case, measurements in groups.items():
        assert len(measurements)==3
        v,w,s=zip(*measurements)
        print(case,span(v),sum(w),"/72",sum(s),"/3")

if __name__=="__main__":
    individual()
    telemetry("final")
    if list((root/"linux").glob("*.csv")):telemetry("linux")
    if list((root/"ec2").glob("*.jsonl")):suite()
