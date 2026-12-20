"""Recompute the Zuse build-profile headline from the archived measurements."""
import json
from pathlib import Path
from statistics import geometric_mean, median

samples = Path(__file__).resolve().parents[1] / 'zbuild' / 'samples'
matrix = {}
for line in (samples / 'profiles.jsonl').read_text().splitlines():
    row = json.loads(line)
    phases = matrix.setdefault(row['case'], {})
    assert row['phase'] not in phases
    phases[row['phase']] = row['ns']


def score(ns, mode, n=8):
    assert len(ns['base']) == len(ns[mode]) == n
    ratios = [a / b for a, b in zip(ns['base'], ns[mode])]
    speed = median(ratios)
    return speed, speed >= 1.03 and sum(r > 1 for r in ratios) * 4 >= 3 * n


choices = {}
holdout = []
for name, phases in matrix.items():
    peak, choice = 1, 'base'
    for mode in ('single', 'thin', 'fat'):
        speed, passed = score(phases['train'], mode)
        if passed and speed > peak:
            peak, choice = speed, mode
    speed, passed = score(phases['main'], choice)
    holdout.append(speed)
    if passed:
        choices[name] = choice

fresh = {}
for line in (samples / 'retest.jsonl').read_text().splitlines():
    row = json.loads(line)
    name = row['case']
    assert name not in fresh and row['checksum']
    assert set(row['ns']) == {'base', choices[name]}
    fresh[name] = score(row['ns'], choices[name], 12)[0]
assert len(matrix) == 24 and fresh.keys() == choices.keys()
for name in sorted(matrix):
    print(f"{name:20} {choices.get(name, 'base'):7} {fresh.get(name, 1):.5f}x")
all_runs = [fresh.get(name, 1) for name in matrix]
print('Before confirmation', geometric_mean(holdout))
print('Fresh, all', geometric_mean(all_runs), 'median', median(all_runs))
print('Fresh, changed', geometric_mean(fresh.values()), 'faster', sum(r > 1 for r in all_runs))
