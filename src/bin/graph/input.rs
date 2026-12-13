use super::Result;
use graph::{Grow, KeyedGraph, schedule::Task};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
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

pub(super) fn build<G: Default + Grow<Value = Task, Edge = ()>>(input: Input) -> Result<G> {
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

pub(super) fn generate(n: usize) -> Input {
    Input {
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
    }
}
