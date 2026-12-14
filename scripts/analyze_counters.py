"""Read a profile.py ZIP and write only aggregate, process-filtered measurements."""
import argparse
import csv
from datetime import datetime
import json
from pathlib import Path
import re
from xml.etree import ElementTree as ET
from zipfile import ZipFile

# Instruments 27.2: metricLegend uses 1-based metric IDs, while the
# CounterMetricByThread stacked bar uses 0-based positions. Cycles is omitted.
FIELDS = {"Useful": "useful", "Instruction Processing Bottleneck": "processing",
          "Instruction Delivery Bottleneck": "delivery", "Discarded Bottleneck": "discarded"}


def positions(toc):
    metadata = toc.find('.//table[@schema="CounterMetricByThread"]').attrib["swift-table"]
    legend = {int(i): label.strip() for i, label in
              re.findall(r"index (\d+): ([^\\]+)", metadata)}
    mapping = re.search(r"areaGraphSepcIndexTometricIndex: \[([^\]]+)\]", metadata)
    indices = {FIELDS[legend[int(i)]]: int(j) for i, j in
               re.findall(r"(\d+): (\d+)", mapping.group(1))}
    if set(indices.values()) != set(range(4)) or len(indices) != 4:
        raise ValueError("Unrecognized CPU Bottlenecks layout")
    return indices


def analyze(archive, summary, samples):
    dynamic = summary["payload"] == "0"
    prefix = "-".join(summary[key] for key in ("operation", "payload", "layout")) + "/"
    stats = json.loads(archive.read(prefix + "workload.json"))
    toc = ET.fromstring(archive.read(prefix + "toc.xml"))
    proc = toc.find("./run/info/target/process")
    if (proc.get("pid") != str(stats["pid"]) or proc.get("return-exit-status") != "0"
            or proc.get("name") != ("dynamic_workload" if dynamic else "counter_workload")):
        raise ValueError("Unexpected target or exit status")
    if dynamic and (summary["status"] != "exported" or
                    (stats["vertices"], stats["edges"]) != (2048, 3071) or
                    any(str(stats[k]) != summary[k] for k in ("iterations","operation","payload","checksum"))):
        raise ValueError(f"Unexpected dynamic workload: {prefix}")
    indices = positions(toc)
    epoch = datetime.fromisoformat(toc.findtext(".//start-date")).timestamp()
    # TOC date has millisecond precision. Ignore both edges of the active batch.
    margin = 50_000_000
    start = stats["start_unix_ns"] - round(epoch * 1e9) + margin
    stop = start + stats["elapsed_ns"] - 2*margin
    table = ET.fromstring(archive.read(prefix + "table-CounterMetricByThread.xml"))
    refs = {item.attrib["id"]: item for item in table.iter() if "id" in item.attrib}

    def resolve(item):
        return refs[item.attrib["ref"]] if "ref" in item.attrib else item

    weights = dict.fromkeys(FIELDS.values(), 0.0)
    active = super_time = count = 0
    for row in table.iter("row"):
        stamp, duration, process, thread, core, values = map(resolve, row)
        if (resolve(process.find("pid")).text != proc.get("pid")
                or "Main Thread" not in thread.get("fmt", "")):
            continue
        t = int(stamp.text)
        dt = max(0, min(stop, t + int(duration.text)) - max(start, t))
        if not dt:
            continue
        bar = list(map(int, values.text.split()))
        total = sum(bar)
        if len(bar) != 4 or not total:
            raise ValueError("Unexpected counter row")
        for key, index in indices.items():
            weights[key] += dt * bar[index] / total
        if dynamic:
            samples.append([summary["operation"], summary["layout"], t, int(duration.text), dt,
                            int("(S Core)" in core.get("fmt", "")), *(bar[indices[k]] for k in weights)])
        active += dt
        count += 1
        if "(S Core)" in core.get("fmt", ""):
            super_time += dt
    if not 0.9 <= active/(stop-start) <= 1.001:
        raise ValueError(f"Check thread coverage for {prefix}")
    result = {k:summary[k] for k in ("operation","payload","layout")}
    result.update(iterations=stats["iterations"], ns_per_iteration=round(stats["elapsed_ns"]/stats["iterations"], 3),
                  ns_per_vertex=round(stats["ns_per_iteration"]/stats["vertices"], 4),
                  intervals=count, coverage_pct=round(100*active/(stop-start), 3),
                  super_pct=round(100*super_time/active, 3))
    if dynamic:
        del result["ns_per_vertex"]
        result["unit"] = "replacement" if summary["operation"] == "churn" else "edge"
        result["ns_per_unit"] = round(stats["ns_per_iteration"] / (8 if result["unit"] == "replacement" else stats["edges"]), 5)
    result.update({k+"_pct":round(100*v/active, 3) for k,v in weights.items()})
    return result, stats["checksum"]


def chart(rows):
    colors = ["#137567", "#ba4d21", "#36589a", "#9272a5"]
    names = ["useful", "processing", "delivery", "discarded"]
    parts = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 860 396">',
             '<rect width="860" height="396" fill="white"/>',
             '<g font-family="Arial,sans-serif" fill="#192d46" font-size="15">',
             '<text x="24" y="34" font-size="20">Apple M5 · CPU Bottlenecks · доля пропускной способности</text>']
    for i, (color, name) in enumerate(zip(colors, names)):
        parts.append(f'<rect x="{26+i*200}" y="57" width="13" height="13" fill="{color}"/>')
        parts.append(f'<text x="{47+i*200}" y="69">{name.title()}</text>')
    for i,row in enumerate(rows):
        x,y = 245,94+i*44+(i//2)*14
        label = f'{row["operation"]} · {row["payload"]} Б · {row["layout"].title()}'
        if row["payload"] == "0":
            label = f'{row["operation"]} · {row["layout"].title()}'
        parts.append(f'<text x="24" y="{y+21}">{label}</text>')
        for name,color in zip(names,colors):
            value=row[name+"_pct"]
            width=value*5.9
            parts.append(f'<rect x="{x}" y="{y}" width="{width}" height="31" fill="{color}"><title>{value}%</title></rect>')
            if width>54:
                parts.append(f'<text x="{x+width/2}" y="{y+21}" text-anchor="middle" fill="white">{value:.1f}%</text>')
            x+=width
    return "\n".join(parts+["</g></svg>\n"])


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("output", type=Path)
    args=parser.parse_args()
    rows=[]
    checks={}
    samples=[]
    with ZipFile(args.archive) as z:
        for summary in csv.DictReader(z.read("summary.csv").decode().splitlines()):
            row, checksum=analyze(z,summary,samples)
            key=(row["operation"],row["payload"])
            if checks.setdefault(key, (checksum,row["iterations"])) != (checksum,row["iterations"]):
                raise ValueError("Mismatched pair")
            rows.append(row)
    pairs = {(r["operation"], r["payload"], r["layout"]) for r in rows}
    expected = {(op, size, layout) for op, size in [("topo", "8"), ("topo", "256"), ("mixed", "256")]
                for layout in ("embedded", "separate")}
    if samples:
        expected = {(op, "0", layout) for op in ("bfs", "topo", "churn")
                    for layout in ("generation", "cross" if op == "churn" else "hash")}
    if len(rows) != 6 or pairs != expected:
        raise ValueError("Expected three complete pairs")
    args.output.mkdir(parents=True,exist_ok=True)
    with (args.output/"counters.csv").open("w",newline="") as stream:
        writer=csv.DictWriter(stream, fieldnames=rows[0],lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    if samples:
        with (args.output/"counter_intervals.csv").open("w", newline="") as stream:
            writer = csv.writer(stream, lineterminator="\n")
            writer.writerow(["operation","layout","timestamp_ns","duration_ns","used_ns","super",*FIELDS.values()])
            writer.writerows(samples)
    (args.output/"counters.svg").write_text(chart(rows))


if __name__=="__main__":
    main()
