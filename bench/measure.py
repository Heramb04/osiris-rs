"""Portable Linux replay. No network, model, desktop, camera or user data."""
import argparse
import csv
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile
import time
from datetime import datetime, timezone

ROOT = Path(__file__).resolve().parents[1]
NODE = os.environ.get("NODE", "node")
BINARY = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "release/examples/catalogue"
NAMES = ["count_ms", "live_ms", "distance_ms", "total_ms"]
COMMAND = {"original": [NODE, "--no-warnings", str(ROOT / "bench/reference.mjs")],
           "rust": [str(BINARY)]}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def generate(path, n):
    # Integer-only generator keeps data stable across Python versions.
    seed = 42
    kinds = [("", "f"), ("jpg", "f"), ("HLS", "sf"), ("mjpeg", "s"), ("mp4", "f"),
             ("iframe", "e"), (" HLS ", "s"), ("other", "f"), ("hls", "e"),
             ("jpeg", "f"), ("jpg", "fe"), ("MJPEG", "s")]
    with path.open("w", encoding="ascii", newline="") as f:
        for i in range(n):
            seed = (1664525 * seed + 1013904223) % (1 << 32)
            kind, flags = kinds[(seed >> 12) % len(kinds)]
            lng, lat = seed % 360000 - 180000, (seed >> 9) % 180000 - 90000
            f.write(f"{kind}\t{flags}\t{lng/1000:.3f}\t{lat/1000:.3f}\n")


def audit(data, folder, n):
    paths = [folder / which for which in COMMAND]
    for which, path in zip(COMMAND, paths):
        with path.open("w") as out:
            subprocess.run([*COMMAND[which], data, "audit"], stdout=out, check=True)
    worst, count = 0, 0
    with paths[0].open() as a, paths[1].open() as b:
        for left, right in zip(a, b, strict=True):
            x, y = left.split(), right.split()
            if len(x) != 4 or len(y) != 4 or x[:3] != y[:3] or int(x[0]) != count:
                raise ValueError(f"Row {count}: format, ordering or selection differs")
            delta = abs(float(x[3]) - float(y[3]))
            if not math.isfinite(delta) or delta > 0.000001:
                raise ValueError(f"Row {count}: distance exceeds 1 mm tolerance")
            worst = max(worst, delta)
            count += 1
    if count != n:
        raise ValueError("Incomplete replay")
    print(f"{count} matching IDs, formats and live flags. Max distance error {worst:.3g} km.")


def trial(command, data, warm, samples):
    # wait4 isolates each child's peak RSS and CPU time on Linux.
    with tempfile.TemporaryFile(mode="w+") as log:
        start = time.perf_counter_ns()
        with subprocess.Popen([*command, data, "measure", str(warm), str(samples)], stdout=log) as proc:
            _, status, usage = os.wait4(proc.pid, 0)
            elapsed = (time.perf_counter_ns() - start) / 1e6
            proc.returncode = os.waitstatus_to_exitcode(status)
            if proc.returncode:
                raise RuntimeError(f"Benchmark exited with {proc.returncode}")
        log.seek(0)
        rows = list(csv.reader(log))
    if len(rows) != samples or any(len(r) != 12 for r in rows):
        raise ValueError("Incorrect sample shape")
    timing = [list(map(float, row[:4])) for row in rows]
    if any(not math.isfinite(t) or t < 0 for sample in timing for t in sample):
        raise ValueError("Invalid elapsed time")
    return timing, {tuple(r[4:]) for r in rows}, [elapsed, (usage.ru_utime + usage.ru_stime)*1000, usage.ru_maxrss]


def run(args, data):
    which, folder = args.mode, args.output
    if folder is None:
        raise ValueError("Supply an empty or previously started record directory")
    folder.mkdir(parents=True, exist_ok=True)
    files = [folder / f"{which}.{ext}" for ext in ("json", "csv", "process.csv")]
    if any(path.exists() for path in files):
        raise FileExistsError("Keep the record immutable. Use another output directory.")
    shared = dict(rows=args.rows, trials=args.trials, warmups=args.warmups, samples=args.samples,
                  fixture_sha256=digest(data), harness_sha256=digest(Path(__file__)),
                  os=platform.system(), arch=platform.machine(), python=platform.python_version())
    baseline = None
    if which == "rust":
        baseline = json.loads((folder / "original.json").read_text())
        if any(baseline[k] != v for k, v in shared.items()):
            raise ValueError("Mismatched dataset, harness or conditions")
    stamp = datetime.now(timezone.utc).isoformat(timespec="seconds")
    signatures, timings, processes = set(), [], []
    for trial_no in range(1, args.trials + 1):
        times, signature, cost = trial(COMMAND[which], data, args.warmups, args.samples)
        signatures.update(signature)
        timings.extend([trial_no, i, *row] for i, row in enumerate(times, 1))
        processes.append([trial_no, *cost])
    if len(signatures) != 1:
        raise ValueError("Non-deterministic output")
    signature = list(map(int, signatures.pop()))
    if sum(signature[:5]) != args.rows or (baseline and baseline["signature"] != signature):
        raise ValueError("Reference signature mismatch")
    sources = (["bench/reference.mjs", "bench/reference/camera-formats.ts", "bench/reference/geo.ts"]
               if which == "original" else ["src/catalogue.rs", "examples/catalogue.rs"])
    version = subprocess.check_output([NODE, "-v"] if which == "original" else ["rustc", "-V"], text=True).strip()
    meta = dict(shared, started_utc=stamp, runtime=version, signature=signature,
                sources={p:digest(ROOT / p) for p in sources})
    for file, header, rows in [(files[1], ["trial","iteration",*NAMES], timings),
                              (files[2], ["trial","wall_ms","cpu_ms","peak_rss_kib"], processes)]:
        with file.open("x", newline="") as f:
            writer = csv.writer(f, lineterminator="\n")
            writer.writerow(header)
            writer.writerows(rows)
    files[0].write_text(json.dumps(meta, indent=2) + "\n")
    print(which, signature, "median ms", [round(statistics.median(x),3) for x in list(zip(*timings))[2:]])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["original", "rust", "audit"])
    parser.add_argument("--output", type=Path)
    for name, default in [("rows",80000),("trials",7),("warmups",5),("samples",20)]:
        parser.add_argument("--"+name, type=int, default=default)
    options = parser.parse_args()
    if min(options.rows, options.trials, options.samples) < 1 or options.warmups < 0:
        parser.error("Counts must be positive, warmups may be zero")
    with tempfile.TemporaryDirectory() as tmp:
        data = Path(tmp) / "rows.tsv"
        generate(data, options.rows)
        if options.mode == "audit":
            audit(data, Path(tmp), options.rows)
        else:
            run(options, data)
