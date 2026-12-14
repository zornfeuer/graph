#!/usr/bin/env python3
"""Record six macOS CPU Counters traces. Never upload traces or change Xcode settings."""
import argparse
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parents[1]
CASES = [("topo", 8, 220000), ("topo", 256, 220000), ("mixed", 256, 600000)]
COUNTERS = re.compile(r"counter|pmc|kpc|bottleneck|cpc|cpu-event|cpu-sampl|pmu", re.I)


def command(args, **kwargs):
    return subprocess.run(args, cwd=ROOT, text=True, check=True, **kwargs)


def capture(*args):
    return command(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.strip()


def build(program):
    print(f"Собираю {program} в release…", flush=True)
    stream = command(["cargo", "build", "--locked", "--release", "--example",
                      program, "--message-format=json-render-diagnostics"],
                     stdout=subprocess.PIPE).stdout
    for line in stream.splitlines():
        item = json.loads(line)
        if item.get("target", {}).get("name") == program and item.get("executable"):
            return item["executable"]
    raise RuntimeError(f"Cargo не сообщил путь к {program}")


def system_info():
    info = {"template": "CPU Counters", "warmup_iterations": 2048}
    for name, args in [
        ("rust", ["rustc", "-vV"]), ("cargo", ["cargo", "-V"]),
        ("os", ["sw_vers"]), ("xcode", ["xcodebuild", "-version"]),
        ("architecture", ["uname", "-m"]),
    ]:
        try:
            info[name] = capture(*args)
        except (OSError, subprocess.CalledProcessError):
            info[name] = "unavailable"
    # Only keep CPU and cache properties. Do not save the full sysctl inventory.
    raw = subprocess.run(["sysctl", "-a"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                         text=True, errors="replace").stdout
    keys = r"(?:machdep\.cpu\.brand_string|hw\.(?:perflevel\d+\.\w+|nperflevels|memsize|ncpu|pagesize|cachelinesize|l[123][di]?cachesize))"
    info["hardware"] = [s for s in raw.splitlines() if re.match(keys + r":", s)]
    return info


def export(tool, trace, folder):
    def xml(path, *options):
        with (folder / "export.log").open("a") as log:
            command([tool, "export", "--input", trace, "--output", path, *options],
                    stdout=log, stderr=subprocess.STDOUT, timeout=180)

    toc = folder / "toc.xml"
    xml(toc, "--toc")
    tables = ET.parse(toc).findall("./run/data/table")
    schemas = sorted({t.get("schema", "") for t in tables})
    (folder / "schemas.txt").write_text("\n".join(schemas))
    exported = []
    for schema in schemas:
        if not COUNTERS.search(schema) or not re.fullmatch(r"[\w.:-]+", schema):
            continue
        path = folder / f"table-{schema}.xml"
        try:
            xml(path, "--xpath", f'/trace-toc/run[@number="1"]/data/table[@schema="{schema}"]')
            count = 0
            for _, element in ET.iterparse(path):
                if element.tag == "row":
                    count += 1
                element.clear()
            if count:
                exported.append(f"{schema} ({count})")
        except (subprocess.SubprocessError, ET.ParseError, OSError) as error:
            with (folder / "export.log").open("a") as log:
                print(schema, error, file=log)
    return exported


def record(tool, trace, folder, args):
    with (folder / "record.log").open("w") as log:
        command([tool, "record", "--template", "CPU Counters", "--output", trace,
                 "--target-stdout", folder / "workload.json", "--time-limit", "90s",
                 "--launch", "--", *args], stdout=log, stderr=subprocess.STDOUT, timeout=240)


def run(folder, tool, smoke, dynamic):
    binary = build("dynamic_workload" if dynamic else "counter_workload")
    cases = [("bfs", 0, 50000), ("topo", 0, 30000), ("churn", 0, 200000)] if dynamic else CASES
    (folder / "system.json").write_text(json.dumps(system_info(), indent=2))
    results = []
    ok = True
    for op, payload, count in cases:
        expected = None
        layouts = ("generation", "cross") if op == "churn" else ("generation", "hash")
        for layout in layouts if dynamic else ("embedded", "separate"):
            label = f"{op}-{payload}-{layout}"
            print(f"[{len(results)+1}/6] {label}", flush=True)
            sub = folder / label
            sub.mkdir()
            iterations = 1000 if smoke else count
            args = [binary, layout, op, str(payload), str(iterations)]
            trace = folder / f"{label}.trace"
            row = dict(layout=layout, operation=op, payload=payload, iterations=iterations,
                       status="incomplete", tables="")
            results.append(row)
            try:
                if smoke:
                    (sub / "workload.json").write_text(capture(*args))
                else:
                    record(tool, trace, sub, args)
                stats = json.loads((sub / "workload.json").read_text())
                if (stats["iterations"], stats["operation"], stats["payload"]) != (iterations, op, payload):
                    raise RuntimeError("Параметры запуска не совпали")
                if expected is not None and expected != stats["checksum"]:
                    raise RuntimeError("Контрольные суммы представлений различаются")
                expected = stats["checksum"]
                row.update(stats)
                if smoke:
                    row["status"] = "smoke-only"
                else:
                    tables = export(tool, trace, sub)
                    row["tables"] = ", ".join(tables)
                    row["status"] = "exported" if tables else "no-counter-tables"
                    if not tables:
                        ok = False
                        print("Нет непустых таблиц счётчиков. Исходная запись сохранена.")
            finally:
                fields = list(dict.fromkeys(key for result in results for key in result))
                with (folder / "summary.csv").open("w", newline="") as out:
                    writer = csv.DictWriter(out, fields)
                    writer.writeheader()
                    writer.writerows(results)
    return ok


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--smoke", action="store_true", help="Проверить шесть нагрузок без Instruments")
    parser.add_argument("--dynamic", action="store_true", help="Удаление и обходы изменяемого графа")
    options = parser.parse_args()
    smoke = options.smoke
    if sys.platform != "darwin":
        parser.error("Для этой записи нужна macOS с Xcode")
    os.umask(0o077)
    target = ROOT / "target"
    target.mkdir(exist_ok=True)
    prefix = ("smoke-" if smoke else "counters-") + time.strftime("%Y%m%d-%H%M%S-")
    folder = Path(tempfile.mkdtemp(prefix=prefix, dir=target))
    print(f"Каталог результатов: {folder}", flush=True)
    ok = False
    try:
        tool = None if smoke else capture("xcrun", "--find", "xctrace")
        ok = run(folder, tool, smoke, options.dynamic)
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError,
            KeyError, ET.ParseError, KeyboardInterrupt) as error:
        reason = str(error) or "Прервано пользователем"
        if getattr(error, "stderr", None):
            reason += "\n" + error.stderr
        (folder / "error.txt").write_text(reason)
        print(reason, file=sys.stderr)
        for log in sorted(folder.glob("*/record.log"), key=lambda p: p.stat().st_mtime)[-1:]:
            print(log.read_text(errors="replace")[-1200:], file=sys.stderr)
    archive = folder.with_suffix(".zip")
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=5) as output:
        for path in folder.rglob("*"):
            relative = path.relative_to(folder)
            if any(part.endswith(".trace") for part in relative.parts):
                continue
            if path.is_file() and not path.is_symlink():
                output.write(path, relative)
    if smoke:
        print("Проверка без аппаратных счётчиков.")
    print(("Результаты" if ok else "Неполная запись, диагностика") + f": {archive}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
