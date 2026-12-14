"""Verify published medians and CPU Bottlenecks shares without Criterion or Xcode."""
import csv
from collections import defaultdict
from math import isclose
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parents[1] / "results/dynamic"


def rows(name):
    with (ROOT / name).open(newline="", encoding="utf-8") as stream:
        yield from csv.DictReader(stream)


def check_timings():
    samples = defaultdict(list)
    for row in rows("samples.csv"):
        key = row["run"], row["mode"], row["op"]
        samples[key].append(float(row["elapsed_ns"]) / int(row["iterations"]))
    counts = defaultdict(int)
    for row in rows("times.csv"):
        key = row["run"], row["mode"], row["op"]
        values = samples.pop(key)
        estimate = float(row["median_ns"])
        if not isclose(median(values), estimate, rel_tol=1e-8):
            raise ValueError(f"Median mismatch for {key}")
        if not float(row["low95_ns"]) <= estimate <= float(row["high95_ns"]):
            raise ValueError(f"Invalid interval for {key}")
        counts[key[0]] += 1
    if samples or counts != {"dynamic": 179, "dynamic-a": 32, "dynamic-b": 32}:
        raise ValueError("Missing or unexpected measurements")
    print("Verified 243 Criterion medians")


def check_counters():
    fields = ("useful", "processing", "delivery", "discarded")
    intervals = defaultdict(list)
    for row in rows("counter_intervals.csv"):
        intervals[row["operation"], row["layout"]].append(row)
    expected = {(op, layout) for op in ("bfs", "topo", "churn")
                for layout in ("generation", "cross" if op == "churn" else "hash")}
    if set(intervals) != expected:
        raise ValueError("Expected three complete counter pairs")
    for row in rows("counters.csv"):
        key = row["operation"], row["layout"]
        batch = intervals.pop(key)
        if len(batch) != int(row["intervals"]):
            raise ValueError(f"Incomplete intervals for {key}")
        totals = dict.fromkeys(fields, 0.0)
        active = 0
        for item in batch:
            duration = int(item["used_ns"])
            if not 0 < duration <= int(item["duration_ns"]):
                raise ValueError(f"Invalid duration for {key}")
            active += duration
            scale = sum(int(item[f]) for f in fields)
            for field in fields:
                totals[field] += duration * int(item[field]) / scale
        for field in fields:
            if round(100 * totals[field] / active, 3) != float(row[field + "_pct"]):
                raise ValueError(f"Mismatch for {key}, {field}")
    if intervals:
        raise ValueError("Unexpected counter intervals")
    print("Verified CPU Bottlenecks shares")


if __name__ == "__main__":
    check_timings()
    check_counters()
