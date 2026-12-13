//! Task scheduling over directed precedence constraints.
mod critical_path;
mod limited;
mod task;

pub use critical_path::{Plan, critical_path};
pub use task::{Assignment, Task, Time};

use crate::{
    Data, Grow, Invalid, Outgoing, VertexId, Vertices,
    algorithms::{Cycle, has_cycle},
};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PlanError {
    #[error(transparent)]
    Cycle(#[from] Cycle),
    #[error("time overflow")]
    Overflow,
    #[error("at least one worker required")]
    NoWorkers,
}

#[derive(Default)]
pub struct Scheduler<G>(G);
impl<G> Scheduler<G> {
    pub fn from_graph(graph: G) -> Self {
        Self(graph)
    }
    pub fn graph(&self) -> &G {
        &self.0
    }
}

impl<G: Grow<Value = Task, Edge = ()>> Scheduler<G> {
    pub fn add_task(&mut self, name: impl Into<String>, duration: u64) -> VertexId {
        self.0.add_vertex(Task {
            name: name.into(),
            duration,
        })
    }
    pub fn depend(&mut self, before: VertexId, after: VertexId) -> Result<(), Invalid> {
        self.0.add_edge(before, after, ())
    }
}

impl<G: Data<Value = Task>> Scheduler<G> {
    pub fn rename(&mut self, id: VertexId, name: impl Into<String>) -> Result<(), Invalid> {
        self.0.get_mut(id)?.name = name.into();
        Ok(())
    }
}

impl<G: Vertices + Outgoing> Scheduler<G> {
    pub fn has_cycle(&self) -> bool {
        has_cycle(&self.0)
    }
}

impl<G: Vertices + Outgoing + Data<Value = Task>> Scheduler<G> {
    pub fn plan(&self) -> Result<Plan, PlanError> {
        critical_path(&self.0, |t| t.duration)
    }
}
