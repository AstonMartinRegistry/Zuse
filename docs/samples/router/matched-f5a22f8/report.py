import csv, statistics as s
from pathlib import Path
for p in sorted(Path(__file__).parent.glob('*.csv')):
 rows=list(csv.DictReader(p.open()))
 target='zio' if p.name.startswith('read') else 'hashbrown'
 for d in dict.fromkeys(r.get('distinct','all') for r in rows):
  print(p.name,d,target,'vs',[(c,round(s.median(v),3),sum(x>1 for x in v),len(v)) for c in ('probe','zmap','std','bstr') if c+'_ns' in rows[0] for v in [[int(r[c+'_ns'])/int(r[target+'_ns']) for r in rows if r.get('distinct','all')==d]]])
