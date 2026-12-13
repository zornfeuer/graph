"""Collect per-sample times and median intervals, keeping runs separate."""
import csv
import json
import sys
from pathlib import Path

dest = Path("results/stage2")
dest.mkdir(parents=True, exist_ok=True)
for name in sys.argv[1:] or ["final", "repeat1", "repeat2"]:
    paths = sorted(Path("target", name).glob("study-*/*/new/estimates.json"))
    if not paths:
        raise SystemExit(f"No study samples for {name}")
    with (dest / f"{name}.csv").open("w", newline="") as file:
        writer = csv.writer(file, lineterminator="\n")
        writer.writerow(["n", "bytes", "order", "operation", "layout", "median_ns",
                         "lower_ns", "upper_ns", "sampling", "iterations", "times_ns"])
        for path in paths:
            _, n, size, order = path.parents[2].name.split("-")
            op, layout = path.parents[1].name.split("_")
            estimate = json.loads(path.read_text())["median"]
            interval = estimate["confidence_interval"]
            sample = json.loads(path.with_name("sample.json").read_text())
            writer.writerow([n, size, order, op, layout, estimate["point_estimate"],
                             interval["lower_bound"], interval["upper_bound"],
                             sample["sampling_mode"], json.dumps(sample["iters"]),
                             json.dumps(sample["times"])])
