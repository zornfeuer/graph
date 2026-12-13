use super::{Assignment, PlanError, Scheduler, Task, Time};
use crate::{
    Data, Outgoing, Vertices,
    algorithms::{Cycle, indegrees},
};
use std::{cmp::Reverse, collections::BinaryHeap};

impl<G: Vertices + Outgoing + Data<Value = Task>> Scheduler<G> {
    /// Non-preemptive list scheduling. Longest ready task first, then smallest ID.
    /// O(E + V log(V+1)) time and O(V) extra space.
    pub fn limited(&self, workers: usize) -> Result<Vec<Assignment>, PlanError> {
        if workers == 0 {
            return Err(PlanError::NoWorkers);
        }
        let g = &self.0;
        let mut free: BinaryHeap<_> = (0..workers.min(g.len())).map(Reverse).collect();
        let mut d = indegrees(g);
        let priority = |v| (g.get(v).unwrap().duration, Reverse(v));
        let mut ready: BinaryHeap<_> = g
            .vertices()
            .filter(|v| d[v.index()] == 0)
            .map(priority)
            .collect();
        let mut running = BinaryHeap::new();
        let mut result = Vec::new();
        let mut start = 0u64;
        loop {
            while !free.is_empty() && !ready.is_empty() {
                let (duration, Reverse(task)) = ready.pop().unwrap();
                let Reverse(worker) = free.pop().unwrap();
                let finish = start.checked_add(duration).ok_or(PlanError::Overflow)?;
                result.push(Assignment {
                    task,
                    worker,
                    time: Time { start, finish },
                });
                running.push(Reverse((finish, worker, task)));
            }
            let Some(&Reverse((next, _, _))) = running.peek() else {
                break;
            };
            start = next;
            while matches!(running.peek(), Some(Reverse((t, _, _))) if *t == start) {
                let Reverse((_, worker, u)) = running.pop().unwrap();
                free.push(Reverse(worker));
                for (v, _) in g.outgoing(u).unwrap() {
                    d[v.index()] -= 1;
                    if d[v.index()] == 0 {
                        ready.push(priority(v))
                    }
                }
            }
        }
        if result.len() == g.len() {
            Ok(result)
        } else {
            Err(Cycle.into())
        }
    }
}
