import csv,statistics as s
for file in ('forward.csv','reverse.csv'):
 rows=list(csv.DictReader(open(file)))
 for col in ('round','time'):
  for width in ('u32','u64'):
   group=[r for r in rows if r['column']==col and r['width']==width]
   assert len(group)==24
   print(file,col,width,group[0]['values'],'itoa us',s.median(int(r['itoa_ns']) for r in group)/1000,end=' ')
   for key in ('write_ns','to_string_ns','lexical_ns'):
    ratios=[int(r[key])/int(r['itoa_ns']) for r in group]
    print(key,round(s.median(ratios),3),sum(x>1 for x in ratios),end=' ')
   print()
