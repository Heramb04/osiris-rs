"""Audit saved evidence without shipping or executing the desktop build in CI."""
import hashlib
import json
import math
import statistics
from pathlib import Path

root = Path(__file__).resolve().parents[1]
record = root / 'bench/results/006'
reference, candidate = [json.loads((record / f'{name}.json').read_text())
                        for name in ('original', 'rust')]
routes = json.loads((root / 'fixtures/routes.json').read_text())
assert reference['inputs'] == candidate['inputs']
assert reference['contract'] == candidate['contract']
assert candidate['fallback_verified'] is True
assert reference['utc'] < candidate['utc']
assert len(routes) == reference['contract']['routes'] == 101
assert hashlib.sha256(json.dumps(sorted(routes)).encode()).hexdigest() == reference['inputs']['routes']
assert len(reference['contract']['checks']) == 17
assert len(reference['contract']['resources']) == 5
for name, data in [('Original', reference), ('Hybrid', candidate)]:
    runs = data['runs']
    assert len(runs) == 3 and all(len(run['cache_ms']) == 30 for run in runs)
    values = sorted(v for run in runs for v in run['cache_ms'])
    assert all(math.isfinite(v) and v > 0 for v in values)
    assert all((run['worker_rss_kib'] > 0) == (name == 'Hybrid') for run in runs)
    median = statistics.median
    ready = median(run['ready_ms'] for run in runs)
    memory = median((run['node_rss_kib'] + run['worker_rss_kib']) / 1024 for run in runs)
    print(f'{name}: startup {ready:.1f} ms, RSS {memory:.1f} MiB, '
          f'cache {median(values):.3f} ms, p95 {values[math.ceil(.95*len(values))-1]:.3f} ms')
