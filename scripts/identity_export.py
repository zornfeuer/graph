"""Keep individual Criterion iterations and elapsed times, grouped by run."""
import csv
import json
from pathlib import Path

dest = Path("results/identity")
dest.mkdir(parents=True, exist_ok=True)
for series, name in [("identity", "survey"), ("identity-a", "repeat1"), ("identity-b", "repeat2")]:
    paths = sorted(Path("target", series).glob("identity-*/*/new/estimates.json"))
    if not paths:
        raise SystemExit(f"No results in target/{series}")
    with (dest / f"{name}.csv").open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["key", "operation", "layout", "units", "median_ns", "lower_ns",
                         "upper_ns", "sampling", "iterations", "times_ns"])
        for path in paths:
            key = path.parents[2].name.split("-")[1]
            op, layout = path.parents[1].name.split("_")
            median = json.loads(path.read_text())["median"]
            interval = median["confidence_interval"]
            sample = json.loads(path.with_name("sample.json").read_text())
            units = {"lookup": 1024, "neighbors": 1024, "resolve": 1024,
                     "vertices": 4096, "edges": 12285}.get(op, 1)
            writer.writerow([key, op, layout, units, median["point_estimate"],
                             interval["lower_bound"], interval["upper_bound"],
                             sample["sampling_mode"], json.dumps(sample["iters"]),
                             json.dumps(sample["times"])])
