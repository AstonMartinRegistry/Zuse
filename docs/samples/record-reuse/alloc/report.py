"""Check the local allocation timing records against the archived suite digest."""
import json
from pathlib import Path
from statistics import median

root = Path(__file__).resolve().parent
run = json.loads((root / 'results.json').read_text())
full = json.loads((root / 'full.json').read_text())
reference = root.parent.parent / 'selected-six-b41b11c/ec2/alloc.jsonl'
assert full['checksum'] == json.loads(reference.read_text().splitlines()[0])['checksum']
assert run['features'] == 'reuse' and run['policy'] == 'paired-v2'
assert [x['stage'] for x in run['timings']] == ['screen', 'confirm']
for stage in run['timings'] + [dict(stage='full', paired_ns=full['paired_ns'])]:
    pairs = stage['paired_ns']
    assert len(pairs) == (12 if stage['stage'] == 'full' else 10)
    assert all(a > 0 and b > 0 for a, b in pairs)
    wins = sum(a > b for a, b in pairs)
    ratio = median(a / b for a, b in pairs)
    if 'passed' in stage:
        assert stage['passed'] and wins == stage['wins']
        assert abs(ratio - stage['median_speedup']) < 1e-10
    print(stage['stage'], f'{ratio:.4f}x', f'{wins}/{len(pairs)}',
          *(f'{median(col)/1e6:.2f} ms' for col in zip(*pairs)))
