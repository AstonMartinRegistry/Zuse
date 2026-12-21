"""Check both balanced runs and recompute paired medians."""
import csv
import itertools
import statistics
import sys
from pathlib import Path
from subprocess import check_output

samples = {
    'globs/paths.txt': (2270905748, 10814, {128: 6793, 4096: 4148}),
    'valid/confirm.csv': (2567246074, 33419, {128: 27927, 4096: 17188}),
}
order = ['rust-bulk-flex','flex-bulk-rust','bulk-flex-rust',
         'rust-flex-bulk','flex-rust-bulk','bulk-rust-flex']
for name,(checksum,size,_) in samples.items():
    with (Path(__file__).resolve().parent.parent/name).open('rb') as sample:
        assert list(map(int,check_output(['cksum'],stdin=sample).split())) == [checksum,size]

def read(path,run=None):
    with open(path,newline='') as file:
        data=list(csv.DictReader(file))
    if run is None:
        return data
    assert len(data)==432
    fields=['file','chunk','spare','blocks','raw_bytes','wire_bytes','round','loops']
    result=[]
    for key,rows in itertools.groupby(data,lambda r:tuple(r[f] for f in fields)):
        rows=list(rows)
        assert [r['position'] for r in rows]==['0','1','2']
        row=dict(zip(fields,key))
        row.update(run=run,order='-'.join(r['method'] for r in rows))
        for r in rows:
            row[r['method']+'_ns']=r['ns']
        result.append(row)
    return result

if len(sys.argv)==1:
    rows=read(Path(__file__).with_name('rounds.csv'))
else:
    assert len(sys.argv)==3, 'report.py [screen.csv confirm.csv]'
    rows=read(sys.argv[1],'screen')+read(sys.argv[2],'confirm')
assert len(rows)==288
wins=0
print('run file chunk spare forward/flex bulk/flex wins')
for run,name,n,extra in itertools.product(['screen','confirm'],samples,[128,4096],[0,64]):
    _,size,wire=samples[name]
    pairs=[]
    for r in rows:
        if (r['run'],r['file'],int(r['chunk']),int(r['spare']))!=(run,name,n,extra):
            continue
        i=len(pairs)
        assert int(r['round'])==i and r['order']==order[(i+(3 if run=='confirm' else 0))%6]
        assert int(r['loops'])==1000 and int(r['blocks'])==(size+n-1)//n
        assert int(r['raw_bytes'])==size and int(r['wire_bytes'])==wire[n]
        a,b,c=[int(r[key+'_ns']) for key in ['rust','bulk','flex']]
        assert min(a,b,c)>0
        pairs.append((a/c,b/c))
    assert len(pairs)==18
    w=sum(min(p)>1 for p in pairs)
    wins+=w
    print(run,name,n,extra,*(f'{statistics.median(values):.3f}' for values in zip(*pairs)),w)
print('flex fastest',wins,'of',len(rows))
