"""Export raw Criterion samples and plot medians from the repository root."""
import csv
import json
from pathlib import Path
import sys

out = Path("results/dynamic")
if "--plot-only" not in sys.argv:
    with (out/"times.csv").open("w") as t, (out/"samples.csv").open("w") as s:
        table, samples = [csv.writer(f, lineterminator="\n") for f in (t,s)]
        table.writerow("run mode op median_ns low95_ns high95_ns".split())
        samples.writerow("run mode op sampling sample iterations elapsed_ns".split())
        for run in ("dynamic","dynamic-a","dynamic-b"):
            paths = sorted((Path("target")/run).glob("dynamic-*/*/new/sample.json"))
            if not paths:
                raise RuntimeError(run)
            for path in paths:
                data = json.loads(path.read_text())
                median = json.loads(path.with_name("estimates.json").read_text())["median"]
                ci = median["confidence_interval"]
                key = [run,path.parents[2].name[8:],path.parents[1].name]
                table.writerow(key+[median["point_estimate"],ci["lower_bound"],ci["upper_bound"]])
                for i,(n,elapsed) in enumerate(zip(data["iters"], data["times"])):
                    samples.writerow(key+[data["sampling_mode"],i,int(n),elapsed])

times = {(r["mode"], r["op"]): float(r["median_ns"])/1000
         for r in csv.DictReader((out/"times.csv").open()) if r["run"]=="dynamic"}
memory = {r["mode"]: int(r["live_bytes"])/1024
          for r in csv.DictReader((out/"memory.csv").open()) if r["operation"]=="graph"}

def panel(x, y, title, labels, values, color):
    parts = [f'<g transform="translate({x} {y})"><text x="0" y="16" font-weight="bold">{title}</text>']
    for i, (name,v) in enumerate(zip(labels,values)):
        top = 32 + i*23
        width = 270*v/max(values)
        parts.append(f'<text x="0" y="{top+12}">{name}</text>'
                     f'<rect x="95" y="{top}" width="{width:.2f}" height="15" rx="2" fill="{color}"/>'
                     f'<text x="445" text-anchor="end" y="{top+12}">{v:.3g}</text>')
    return "".join(parts)+"</g>"

def plot(name, rows):
    height = 20
    body = []
    for left,right in rows:
        for i,(title,labels,values) in enumerate((left,right)):
            body.append(panel(24+485*i,height,title,labels,values,["#116763","#4157ad"][i]))
        height += 58+23*max(len(left[1]),len(right[1]))
    Path("docs",name+".svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 980 {height}" font-family="sans-serif" font-size="15" fill="#192d43">'
        '<rect width="100%" height="100%" fill="white"/>'+''.join(body)+'</svg>\n')

modes = "Shift Swap Holes Reuse Generation Packed Hash Reverse Cross".split()
def by_mode(title, op):
    return title,modes,[times[m,op] for m in modes]

plot("dynamic",[
    (by_mode("Удаление листа, мкс","leaf"), by_mode("Удаление корня, мкс","root")),
    (by_mode("Восемь замен, мкс","mix0"),by_mode("Восемь замен и 16 BFS, мкс","mix16")),
    (by_mode("Один BFS, мкс","bfs"),("Живая куча графа, КиБ",modes,[memory[m] for m in modes]))
])
pct = ["100","90","75","50","25","10"]
def occupancy(title,op):
    return title,[p+"%" for p in pct],[times["random"+p,op] for p in pct]

def age(mode):
    return "Сортировка · "+mode+", мкс",["0","1×V","10×V","100×V"],[times[mode,"age"+r] for r in ["0","1","10","100"]]

plot("fragmentation",[
    (occupancy("Заполнение · BFS, мкс","bfs"),occupancy("Заполнение · сортировка, мкс","topo")),
    (age("Holes"),age("Generation")),
    (("128 BFS с подготовкой, мкс",["Слоты","Плотный","CSR"],[times["random10",k+"128"] for k in ("keep","pack","snapshot")]),
     ("Пакетное удаление, мкс",["Сдвиг 1","Пакет 1","Сдвиг 16","Пакет 16","Сдвиг 128","Пакет 128"],[times["batch",k+str(n)] for n in (1,16,128) for k in ("shift","rebuild")]))
])
