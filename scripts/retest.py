"""Retime frozen Zuse choices from the matrix directory on an assigned bench CPU."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

os.sched_setaffinity(0, {int(os.environ['ZQ_CPUS'].split(',')[0])})
checks = json.loads(Path('../../zbench/checksums/main.json').read_text())
for spec in sys.argv[1:]:
    name, profile = spec.split(':')
    ns = {'base': [], profile: []}
    for i in range(12):
        for mode in list(ns)[::(-1)**i]:
            binary = f'{mode}/release/zb_{name}'
            start = time.perf_counter_ns()
            output = subprocess.check_output([binary], text=True)
            ns[mode].append(time.perf_counter_ns() - start)
            if output.split()[-1] != checks[name]:
                raise ValueError((name, mode, output))
    print(json.dumps(dict(case=name, ns=ns, checksum=checks[name])), flush=True)
