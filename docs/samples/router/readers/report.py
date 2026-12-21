import csv,sys,statistics as s
from itertools import groupby
for path,it in groupby(csv.DictReader(sys.stdin),lambda r:r["input"]):
    rows=list(it)
    print(path, len(rows), rows[0]["lines"])
    for name in ["bstr_ns","linereader_ns","std_ns"]:
        xs=[int(r[name])/int(r["zio_ns"]) for r in rows]
        print(name, "zio median %.4fx"%s.median(xs),"wins",sum(x>1 for x in xs))
