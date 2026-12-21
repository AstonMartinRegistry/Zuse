import csv,statistics,itertools,sys
for fn in sys.argv[1:]:
 with open(fn) as f:
  for name,rows in itertools.groupby(csv.DictReader(f),lambda r:(r['data'],r['case'])):
   xs=[int(r['zglob_ns'])/int(r['direct_ns']) for r in rows]
   assert len(xs)==20
   print(fn,name,round(statistics.median(xs),3),sum(r>1 for r in xs))
