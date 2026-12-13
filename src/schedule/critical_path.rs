use super::{PlanError, Time};
use crate::{Data, Outgoing, VertexId, Vertices, algorithms::topological};

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub order: Vec<VertexId>,
    pub critical: Vec<VertexId>,
    pub makespan: u64,
    /// Indexed by VertexId::index(), independently of execution order.
    pub times: Vec<Time>,
}

/// Longest vertex-weighted path and earliest times. O(V + E) time, O(V) space
/// for constant-time duration extraction and indexed data access.
pub fn critical_path<G: Vertices + Outgoing + Data>(
    g: &G,
    duration: impl Fn(&G::Value) -> u64,
) -> Result<Plan, PlanError> {
    let order = topological(g)?;
    let mut times = vec![Time::default(); g.len()];
    let mut parent = vec![None; g.len()];
    let mut end = None;
    let mut makespan = 0;
    for &u in &order {
        let time = &mut times[u.index()];
        let finish = time
            .start
            .checked_add(duration(g.get(u).expect("vertex from topological order")))
            .ok_or(PlanError::Overflow)?;
        time.finish = finish;
        if finish >= makespan {
            end = Some(u);
            makespan = finish
        }
        for (v, _) in g.outgoing(u).expect("vertex from topological order") {
            let i = v.index();
            if parent[i].is_none() || finish > times[i].start {
                times[i].start = finish;
                parent[i] = Some(u)
            }
        }
    }
    let mut critical = Vec::new();
    while let Some(u) = end {
        critical.push(u);
        end = parent[u.index()]
    }
    critical.reverse();
    Ok(Plan {
        order,
        critical,
        makespan,
        times,
    })
}
