"""Export Criterion's most recent estimates. Run from the repository root."""
import csv
import json
import sys
from pathlib import Path

out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["shape", "vertices", "edges", "vertex_bytes", "edge_bytes",
              "operation", "layout", "median_ns", "lower_ns", "upper_ns"])
root = Path(sys.argv[1] if len(sys.argv) > 1 else "target/criterion")
for path in sorted(root.glob("*/*/new/estimates.json")):
    if path.parents[2].name.startswith(("study-", "dynamic-", "identity-")):
        continue
    shape, n, m, v, e = path.parents[2].name.split("-")
    op, layout = path.parents[1].name.split("_")
    median = json.loads(path.read_text())["median"]
    ci = median["confidence_interval"]
    out.writerow([shape, n, m, v[1:], e[1:], op, layout, median["point_estimate"],
                  ci["lower_bound"], ci["upper_bound"]])
