import sys,itertools,csv,statistics
for fn in sys.argv[1:]:
 with open(fn) as f:
  print(fn)
  for (name,case,mode),rows in itertools.groupby(csv.DictReader(f),lambda r:(r['data'],r['case'],r['mode'])):
   xs=[int(r['globset_ns'])/int(r['fast_ns'] or r['direct_ns']) for r in rows]
   assert len(xs)==20
   print(name,case,mode,round(statistics.median(xs),3),sum(x>1 for x in xs))
