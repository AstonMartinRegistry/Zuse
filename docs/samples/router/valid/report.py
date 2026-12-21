import csv,sys,itertools,statistics
for file in sys.argv[1:]:
 print(file,'smooth relative to std compat basic ascii-shortcut')
 for case,rows in itertools.groupby(csv.DictReader(open(file)),lambda r:r['name']):
  rows=list(rows)
  assert len(rows)==20
  print(case,*(round(statistics.median(int(r[k+'_ns'])/int(r['smooth_ns']) for r in rows),3) for k in ('std','compat','basic','ascii')),sum(all(int(r[k+'_ns'])>int(r['smooth_ns']) for k in ('std','compat','basic','ascii')) for r in rows))
