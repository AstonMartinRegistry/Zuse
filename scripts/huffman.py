"""Verify sample counts and reproduce decoder ratios on identical frames."""
from collections import defaultdict
from pathlib import Path
from statistics import median

folder = Path(__file__).resolve().parents[1] / 'docs' / 'samples' / 'huffman'
for trial in 'AB':
    samples = defaultdict(lambda: defaultdict(dict))
    for line in (folder / (trial + '.txt')).read_text().splitlines():
        name, n, size, streams, r, method, t = line.split()
        row = samples[name, n, size, streams][method]
        assert r not in row
        row[r] = int(t)
    assert len(samples) == 10
    for case, methods in samples.items():
        assert all(len(d) == 16 for d in methods.values())
        denom = median(methods['zhuff'].values())
        print(trial, case[0], {m: round(median(d.values())/denom, 4)
                              for m, d in methods.items() if m != 'zhuff'})

# Compare the same source slices, each encoded in its decoder's own format.
lanes = defaultdict(lambda: defaultdict(dict))
for line in (folder.parent / 'lane.txt').read_text().splitlines():
    source, method, size, trial, ns = line.split()
    if method in ('original', 'HUF'):
        times = lanes[Path(source).name][method]
        assert trial not in times and int(ns) > 0
        times[trial] = int(ns)
assert len(lanes) == 6
ratios = []
for name, methods in sorted(lanes.items()):
    original, huf = methods['original'], methods['HUF']
    assert original.keys() == huf.keys() and len(huf) == 12
    ratio = median(original.values()) / median(huf.values())
    ratios.append(ratio)
    print(name, 'Zstandard HUF vs zhuff', f'{ratio:.4f}x')
assert (round(min(ratios), 2), round(max(ratios), 2)) == (1.12, 1.26)
