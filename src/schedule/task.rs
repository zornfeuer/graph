use crate::VertexId;

#[derive(Debug)]
pub struct Task {
    pub name: String,
    pub duration: u64,
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub struct Time {
    pub start: u64,
    pub finish: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Assignment {
    pub task: VertexId,
    pub worker: usize,
    pub time: Time,
}
