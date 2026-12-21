import csv, statistics as stats
for seed in [4138,90371]:
 rows=list(csv.DictReader(open(str(seed)+'.csv')))
 assert len(rows)==432
 print('seed',seed,'operation, bytes, simd-vs-023 median and wins, simd-vs-022 median and wins')
 for mode in ['encode','decode']:
  for n in sorted(set(int(r['bytes']) for r in rows)):
   cases=[r for r in rows if int(r['bytes'])==n and r['mode']==mode]
   assert len(cases)==24
   print(mode,n,end=' ')
   for key in ['base64_023_ns','base64_022_ns']:
    ratios=[int(r[key])/int(r['simd_ns']) for r in cases]
    print(round(stats.median(ratios),3),sum(x>1 for x in ratios),end=' ')
   print()
