"""Recreate the scorecard from the included nanosecond observations."""
import csv, json, statistics
from pathlib import Path
root = Path(__file__).resolve().parents[1] / 'zbuild'
modes = ['single', 'thin', 'fat']
scores = {}
for line in (root / 'samples/profiles.jsonl').read_text().splitlines():
    row = json.loads(line)
    k = row['case'], row['phase']
    assert k not in scores
    assert all(len(a) == 8 and min(a) > 0 for a in row['ns'].values())
    times = {m: statistics.median(t) for m,t in row['ns'].items()}
    scores[k] = [times['base']/1e6, *(times['base']/times[m] for m in modes)]
assert len(scores) == 48 and all((name,phase) in scores for name,_ in scores for phase in ('train','main'))
with (root/'profile-matrix.csv').open('w',newline='') as f:
    writer = csv.writer(f,lineterminator='\n')
    writer.writerow(['workload','input','baseline_ms',*modes])
    for (case,phase),results in sorted(scores.items()):
        writer.writerow([case,phase,*[round(x,4) for x in results]])
for phase in ('main','train'):
    for i,mode in enumerate(modes,1):
        values = [t[i] for (_,p),t in scores.items() if p==phase]
        print(phase, mode, 'mean %.4f min %.4f max %.4f' % (statistics.geometric_mean(values),min(values),max(values)))
