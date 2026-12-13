#![forbid(unsafe_code)]

use graph::{algorithms::topological, schedule::*, *};
use serde::{Deserialize, Serialize};
use std::{env, error::Error, fs};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    tasks: Vec<Record>,
    #[serde(default)]
    dependencies: Vec<[String; 2]>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    key: String,
    name: String,
    duration: u64,
}

fn build<G: Default + Grow<Value = Task, Edge = ()>>(input: Input) -> Result<G> {
    let mut g = KeyedGraph::<String, G>::default();
    for Record {
        key,
        name,
        duration,
    } in input.tasks
    {
        g.insert(key, Task { name, duration })?;
    }
    for [a, b] in input.dependencies {
        g.add_edge(g.resolve(&a)?, g.resolve(&b)?, ())?
    }
    Ok(g.into_inner())
}

fn show<G: Vertices + Outgoing + Data<Value = Task>>(g: G, mode: &str) -> Result<()> {
    let s = Scheduler::from_graph(g);
    let label = |v: VertexId| format!("#{} {}", v.index(), s.graph().get(v).unwrap().name);
    let path = |vs: Vec<VertexId>| vs.into_iter().map(label).collect::<Vec<_>>().join(" → ");

    match mode {
        "order" => println!("{}", path(topological(s.graph())?)),
        "critical" => {
            let p = s.plan()?;
            println!("{} ({} ед.)", path(p.critical), p.makespan)
        }
        "plan" => {
            let p = s.plan()?;
            for v in p.order {
                let t = p.times[v.index()];
                println!("{}..{} {}", t.start, t.finish, label(v))
            }
            println!("Минимум {}", p.makespan)
        }
        _ => {
            let jobs = s.limited(mode.parse()?)?;
            let total = jobs.iter().map(|j| j.time.finish).max().unwrap_or(0);
            for j in jobs {
                println!(
                    "{}..{} W{} {}",
                    j.time.start,
                    j.time.finish,
                    j.worker,
                    label(j.task)
                )
            }
            println!("Эвристика, время {total}")
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, n] if cmd == "generate" => {
            let n: usize = n.parse()?;
            let input = Input {
                tasks: (0..n)
                    .map(|i| Record {
                        key: i.to_string(),
                        name: format!("Task {i}"),
                        duration: (i % 7 + 1) as u64,
                    })
                    .collect(),
                dependencies: (1..n)
                    .map(|i| [((i - 1) / 2).to_string(), i.to_string()])
                    .collect(),
            };
            println!("{}", serde_json::to_string_pretty(&input)?);
            Ok(())
        }
        [file, layout, mode] => {
            let input = serde_json::from_slice(&fs::read(file)?)?;
            match layout.as_str() {
                "embedded" => show(build::<Embedded<_, _>>(input)?, mode),
                "separate" => show(build::<Separate<_, _>>(input)?, mode),
                "csr" => show(Csr::from(build::<Separate<_, _>>(input)?), mode),
                _ => Err("unknown layout".into()),
            }
        }
        _ => Err(
            "graph generate N | graph FILE embedded|separate|csr order|critical|plan|WORKERS"
                .into(),
        ),
    }
}
