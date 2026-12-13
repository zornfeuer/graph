#![forbid(unsafe_code)]

use graph::{algorithms::topological, schedule::*, *};
mod input;
use input::{build, generate};
use std::{env, error::Error, fs};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn show<G: Vertices + Outgoing + Data<Value = Task>>(g: G, mode: &str) -> Result<()> {
    let s = Scheduler::from_graph(g);
    let label = |v: VertexId| {
        format!(
            "#{} {}",
            v.index(),
            s.graph().get(v).expect("task from plan").name
        )
    };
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
            let jobs = s.limited(
                mode.parse()
                    .map_err(|_| "expected order, critical, plan or a positive worker count")?,
            )?;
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

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("graph: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, n] if cmd == "generate" => {
            let n: usize = n.parse()?;
            let input = generate(n);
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
