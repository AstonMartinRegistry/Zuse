"""Summarize within-round speedups over the combined candidate."""
import csv
from collections import defaultdict
from pathlib import Path
from statistics import median
import sys

def summarize(path):
    groups=defaultdict(dict)
    with path.open() as data:
        for row in csv.DictReader(data):
            key=(int(row['rows']),int(row['keys']),row['shape'])
            i=int(row['round'])
            if i in groups[key]:
                raise ValueError('duplicate measurement')
            groups[key][i]=[int(row[name+'_ns']) for name in ('stock','phase1','tuned','phase2')]
    if len(groups)!=14:
        raise ValueError('missing cases')
    for key, rounds in groups.items():
        if sorted(rounds)!=list(range(24)):
            raise ValueError('missing rounds')
        pairs=[[t[j]/t[-1] for t in rounds.values()] for j in range(3)]
        print(path.stem,*key,*(f'{median(p):.3f}' for p in pairs),*(sum(x>1 for x in p) for p in pairs))

def controls(path):
    groups=defaultdict(dict)
    with path.open() as data:
        for row in csv.DictReader(data):
            rounds=groups[row['case']]
            i=int(row['round'])
            if i in rounds:
                raise ValueError('duplicate round')
            rounds[i]=int(row['control_ns'])/int(row['zuse_ns'])
    if len(groups)!=20:
        raise ValueError('missing control cases')
    for name,rounds in groups.items():
        if sorted(rounds)!=list(range(24)):
            raise ValueError('missing rounds')
        values=rounds.values()
        print(path.stem,name,f'{median(values):.3f}',sum(v>1 for v in values))

if __name__=='__main__':
    print('seed rows keys shape stock phase1 tuned wins_stock wins_phase1 wins_tuned')
    for path in (map(Path,sys.argv[1:]) if sys.argv[1:] else sorted(Path(__file__).parent.glob('*.csv'))):
        (controls if path.name.startswith("control-") else summarize)(path)
