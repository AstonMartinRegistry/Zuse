import csv,statistics,sys
for path in sys.argv[1:]:
 rows=list(csv.DictReader(open(path)))
 print(path)
 for d in sorted({int(row["distinct"]) for row in rows}):
  tests=[{k:int(v) for k,v in row.items()} for row in rows if int(row["distinct"])==d]
  assert len(tests)==24
  print(d, end=' ')
  for a,b in [('zmap','hashbrown'), ('std','zmap'),('std','hashbrown')]:
   ratios=[r[a+'_ns']/r[b+'_ns'] for r in tests]
   print(b+'-vs-'+a,round(statistics.median(ratios),3),sum(x>1 for x in ratios),end=' ')
  print()
