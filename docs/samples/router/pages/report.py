import csv, statistics, sys
for path in sys.argv[1:]:
    rows = list(csv.DictReader(open(path)))
    assert len(rows) == 144
    print(path, 'median us zsort/itertools/prefix/window | paired speedup vs zsort and wins')
    for kind in ['wide','ties']:
        for off in [0,500,45000]:
            group = [row for row in rows if row['keys']==kind and int(row['offset'])==off]
            assert len(group)==24
            cols = [[int(row[col+'_ns']) for row in group] for col in ('zsort','itertools','prefix','window')]
            print(kind,off,*(round(statistics.median(col)/1000,1) for col in cols), end=' | ')
            for col in cols[1:]:
                ratios = [z/b for z,b in zip(cols[0],col)]
                print(round(statistics.median(ratios),3),sum(x>1 for x in ratios),end='  ')
            print()
