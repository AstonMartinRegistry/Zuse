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
