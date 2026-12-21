import csv,statistics,sys,itertools
for file in sys.argv[1:]:
    with open(file) as f:
        rows=list(csv.DictReader(f))
    assert len(rows)==200
    print(file)
    for key,g in itertools.groupby(rows, lambda row: (row['dataset'],row['case'])):
        group=list(g)
        assert len(group)==20 and sum(row['first']=='glob' for row in group)==10
        ratios=[int(row['glob_ns'])/int(row['globset_ns']) for row in group]
        print(*key, group[0]['matched_paths'], '%.3fx'%statistics.median(ratios),sum(r>1 for r in ratios),'/20')
