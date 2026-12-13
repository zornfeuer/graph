"""Generate log-scale dot plots and a linear memory chart without dependencies."""
import csv
import math
from pathlib import Path
from xml.sax.saxutils import escape

root = Path("results/identity")
keys = [("dense", "Плотный u64"), ("sparse", "Разреженный u64"),
        ("short", "String · 8 Б"), ("long", "String · 128 Б"),
        ("arc", "Arc<str> · 128 Б"), ("tuple", "4 × u64")]
palette = {"indexed": ("Indexed", "#586174"), "keyed": ("Keyed", "#087467"),
           "repeated": ("Keyed на строку", "#aa3b68"), "hash": ("HashMap", "#2457a5"),
           "tree": ("BTreeMap", "#a4460a")}


def load(name):
    with (root / f"{name}.csv").open() as f:
        return {(r["key"], r["operation"], r["layout"]): r for r in csv.DictReader(f)}


times = load("survey")
memory = load("memory")


def text(x, y, label, size=14, anchor="start", color="#182c46"):
    return (f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="Arial,sans-serif" '
            f'font-size="{size}" fill="{color}">{escape(label)}</text>')


def plot(op, title, layouts, ticks, unit):
    items = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 920 500">',
             '<rect width="920" height="500" fill="white"/>',
             text(24, 31, title, 21), text(24, 57, unit)]
    for i, layout in enumerate(layouts):
        label, color = palette[layout]
        items.append(text(24+i*175, 87, "●  " + label, 15, color=color))
    left = 185

    def x(v):
        if op == "graph":
            return left + 625*v/ticks[-1]
        return left + 670*math.log(v/ticks[0])/math.log(ticks[-1]/ticks[0])

    for t in ticks:
        items.append(f'<path d="M{x(t)} 105 V456" stroke="#d4dfe8"/>')
        items.append(text(x(t), 481, f"{t:g}", anchor="middle"))
    for i, (key, name) in enumerate(keys):
        center = 132 + i*59
        items.append(text(22, center+5, name))
        for j, layout in enumerate(layouts):
            label, color = palette[layout]
            y = center + (j-(len(layouts)-1)/2)*10
            index = ("id" if layout == "indexed" else key, op, layout)
            if op == "graph":
                v = int(memory[index]["live_bytes"])/2**20
                items.append(f'<rect x="{left}" y="{y-4}" width="{x(v)-left}" height="8" fill="{color}"/>')
                items.append(text(x(v)+6, y+4, f"{v:.2f}", 11, color=color))
            else:
                r = times[index]
                divisor = int(r["units"]) * (1000 if op == "bfs" else 1)
                v, low, high = [float(r[k])/divisor for k in ("median_ns", "lower_ns", "upper_ns")]
                items.append(f'<path d="M{x(low)} {y} H{x(high)}" stroke="{color}" stroke-width="2"/>')
                items.append(f'<circle cx="{x(v)}" cy="{y}" r="4" fill="{color}">'
                             f'<title>{label} {v:.3f} [{low:.3f}, {high:.3f}]</title></circle>')
    (root / f"{op}.svg").write_text("\n".join(items+["</svg>\n"]))


plot("bfs", "BFS · один и тот же граф, разные способы доступа", list(palette),
     [10, 20, 50, 100, 200, 500, 1000, 2000],
     "Мкс на обход · логарифмическая шкала · Keyed разрешает старт один раз")
plot("lookup", "Чтение значения по ключу", ["indexed", "keyed", "hash", "tree"],
     [0.25, 0.5, 1, 2, 5, 10, 20, 50, 100, 200],
     "Нс на запрос в пакете из 1024 обращений · логарифмическая шкала")
plot("graph", "Память построенного графа", ["indexed", "keyed", "hash", "tree"],
     [0, 0.5, 1, 1.5, 2, 2.5, 3], "МиБ · 4096 вершин и 12 285 дуг · без рабочих массивов обхода")
