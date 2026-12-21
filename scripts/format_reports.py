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


def reused_text():
    """Pool two orders and compare medians for checked, borrowed text."""
    import csv
    cases = defaultdict(lambda: defaultdict(dict))
    with (folder / 'reuse.csv').open(newline='') as f:
        for run, case, count, text, trial, method, ns, size in csv.reader(f):
            assert text == 'true' and int(size) > 0
            samples = cases[case, int(count)][method]
            key = run, int(trial)
            assert key not in samples
            samples[key] = float(ns)
    for case, methods in cases.items():
        assert len(methods) == 9 and all(len(x) == 36 for x in methods.values())
        elapsed = {k: median(x.values()) for k, x in methods.items()}
        assert all(samples.keys() == methods['stock'].keys() for samples in methods.values())
        fresh = min(('lex_new', 'itoap_new'), key=elapsed.get)
        print('fresh text', case, fresh, round(elapsed[fresh] / elapsed['stock'], 4))
        best = min(('lex', 'itoa', 'itoap', 'itoap_vec'), key=elapsed.get)
        print('reused text', case, best, round(elapsed[best] / elapsed['reuse'], 4))


reused_text()
