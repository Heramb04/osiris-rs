"""Regenerate the results table from raw measurements, without rerunning the benchmark."""
import csv
import json
import math
from pathlib import Path
import statistics
import sys

root = Path(sys.argv[1])
data = {}
for name in ("original", "rust"):
    meta = json.loads((root / f"{name}.json").read_text())
    if name == "original":
        ref = meta
    elif any(ref[x] != meta[x] for x in ("fixture_sha256", "rows", "signature", "samples", "trials", "warmups", "harness_sha256")):
        raise ValueError("Incompatible records")
    fields = {}
    for ext, size in [("csv",meta["samples"]*meta["trials"]), ("process.csv",meta["trials"])]:
        with (root / f"{name}.{ext}").open() as f:
            rows = list(csv.DictReader(f))
        if len(rows) != size:
            raise ValueError("Incomplete samples")
        for key in rows[0]:
            values = sorted(float(r[key]) for r in rows)
            if not all(math.isfinite(x) and x >= 0 for x in values):
                raise ValueError("Invalid value")
            fields[key] = statistics.median(values), values[math.ceil(size*.95)-1]
    data[name] = fields

print("| Metric | TypeScript | Rust | Reduction |")
print("| --- | ---: | ---: | ---: |")
for key, label, percentile in [
    ("count_ms", "Format counts", 0), ("live_ms", "Live selection", 0),
    ("distance_ms", "Distances", 0), ("total_ms", "Combined median", 0),
    ("total_ms", "Combined p95", 1), ("wall_ms", "Process elapsed", 0),
    ("cpu_ms", "Process CPU time", 0), ("peak_rss_kib", "Process peak RSS", 0)]:
    unit, scale = ("MiB", 1024) if key == "peak_rss_kib" else ("ms", 1)
    a,b = [d[key][percentile] / scale for d in data.values()]
    change = f"{(a-b)/a:.1%}" if a else "n/a"
    print(f"| {label} | {a:.3f} {unit} | {b:.3f} {unit} | {change} |")
