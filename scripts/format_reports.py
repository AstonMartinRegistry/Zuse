"""Compare paired timings with the fastest external writer by median time."""
from collections import defaultdict
from pathlib import Path
from statistics import median

folder = Path(__file__).resolve().parents[1] / 'docs' / 'samples' / 'format'
for letter in 'CDEF':
    rounds = 48 if letter in 'CD' else 24
    cases = defaultdict(lambda: defaultdict(dict))
    for line in (folder / (letter + '.txt')).read_text().splitlines():
        case, count, trial, method, ns = line.split()
        times = cases[case, int(count)][method]
        assert trial not in times
        times[trial] = int(ns)
    for case, methods in cases.items():
        assert all(len(row) == rounds for row in methods.values())
        external = set(methods) - {'quad', 'zraw', 'ztext', 'pair'}
        best = min(external, key=lambda m: median(methods[m].values()))
        ratios = [methods[best][i]/t for i, t in methods['quad'].items()]
        print(letter, case, best, round(median(ratios), 4), sum(x > 1 for x in ratios), rounds)
