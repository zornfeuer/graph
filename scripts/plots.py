"""Rebuild SVG figures from the final survey and heap profiles (Python stdlib)."""
import csv
import math
from pathlib import Path

data = Path("results/stage2")
out = Path("docs")
blue, green, ink = "#2855a2", "#087766", "#162943"


def rows(name):
    with (data / f"{name}.csv").open() as file:
        yield from csv.DictReader(file)


def text(x, y, label, anchor="middle", size=14, color=ink):
    return (f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
            f'font-family="Arial,sans-serif" font-size="{size}">{label}</text>')


def save(name, parts):
    (out / f"{name}.svg").write_text(
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 380">'
        '<rect width="800" height="380" fill="white"/>\n'
        + "\n".join(parts) + "</svg>\n")


times = {(int(r["n"]), int(r["bytes"]), r["layout"]): float(r["median_ns"])/1000
         for r in rows("final") if r["operation"] == "topo" and r["order"] == "natural"}
payloads = sorted({p for n, p, _ in times if n == 8192})
sizes = sorted({n for n, p, _ in times if p == 256})


def lines(name, title, labels, xlabel, series, ticks, scale=float):
    parts = [text(32, 32, title, "start", 20), text(420, 365, xlabel)]
    points = [value for _, _, values in series for value in values]
    if min(points) < ticks[0] or max(points) > ticks[-1]:
        if scale is math.log10:
            ticks = [10**i for i in range(math.floor(math.log10(min(points))),
                                          math.ceil(math.log10(max(points)))+1)]
        else:
            low = min(1, min(points)) if name == "speedup" else min(points)
            high = max(1, max(points)) if name == "speedup" else max(points)
            step = 10 ** math.floor(math.log10(max(high-low, 0.001)))
            if (high-low)/step < 3:
                step /= 2
            ticks = [i*step for i in range(math.floor(low/step), math.ceil(high/step)+2)]
    def x(i):
        return 84 + i * 664 / (len(labels)-1)
    def y(v):
        return 299 - 211 * (scale(v)-scale(ticks[0])) / (scale(ticks[-1])-scale(ticks[0]))
    for t in ticks:
        shade = ink if name == "speedup" and t == 1 else "#d6dfe9"
        parts.extend([text(67, y(t)+5, f"{t:g}", "end"),
                      f'<path d="M76 {y(t)} H758" stroke="{shade}"/>'])
    for i, label in enumerate(labels):
        parts.append(text(x(i), 325, label))
    for j, (label, color, values) in enumerate(series):
        assert min(values) >= ticks[0] and max(values) <= ticks[-1]
        parts.append(text(85+160*j, 63, label, "start", 16, color))
        points = " ".join(f"{x(i):.1f},{y(v):.1f}" for i,v in enumerate(values))
        parts.append(f'<polyline points="{points}" stroke="{color}" stroke-width="2.6" fill="none"/>')
        for i,v in enumerate(values):
            parts.append(f'<circle cx="{x(i)}" cy="{y(v)}" r="4" fill="{color}"><title>{v:.3f}</title></circle>')
    save(name, parts)


def pair(keys):
    return [(layout.title(), color, [times[n,p,layout] for n,p in keys])
            for layout,color in [("embedded",blue),("separate",green)]]


by_size = pair([(8192,p) for p in payloads])
lines("payload", "Сортировка 8192 вершин · мкс", payloads, "Данные вершины, байт",
      by_size, [30, 35, 40, 45, 50, 55, 60])
lines("scale", "Сортировка · мкс, логарифмическая шкала", sizes,
      "Число вершин при 256 байтах на вершину", pair([(n,256) for n in sizes]),
      [0.5, 1, 5, 10, 50, 100, 500, 1000, 5000, 10000], math.log10)
lines("speedup", "Ускорение Separate · 8192 вершины", payloads,
      "Данные вершины, байт", [("Время Embedded / время Separate", green,
      [a/b for a,b in zip(by_size[0][2],by_size[1][2])])], [0.8,0.9,1,1.1,1.2,1.3,1.4,1.5])

parts = [text(32,32,"Память графа · 8192 вершины, МиБ", "start",20),
         text(180,66,"После построения","start",16,green),text(405,66,"Пик","start",16,blue)]
for i,(r,name) in enumerate(zip(rows("memory"),["Embedded","Separate","CSR из Separate","CSR из Embedded"])):
    top = 90 + i*68
    parts.append(text(155,top+27,name,"end"))
    for j,(field,color) in enumerate([("live_bytes",green),("peak_bytes",blue)]):
        v = int(r[field])/2**20
        parts.append(f'<rect x="175" y="{top+j*23}" width="{v*110}" height="18" fill="{color}"/>')
        parts.append(text(184+v*110,top+j*23+14,f"{v:.2f}","start"))
save("memory",parts)
