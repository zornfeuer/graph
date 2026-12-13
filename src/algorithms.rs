//! Dense IDs and valid edge targets are required. Bounds assume O(1) row access.
use crate::{Invalid, Outgoing, VertexId, Vertices};

/// Reachable vertices in breadth-first order. O(V + E_reachable) time, O(V) space.
pub fn bfs(g: &(impl Vertices + Outgoing), start: VertexId) -> Result<Vec<VertexId>, Invalid> {
    let mut seen = vec![false; g.len()];
    *seen.get_mut(start.index()).ok_or(Invalid(start))? = true;
    let mut order = vec![start];
    let mut head = 0;
    while head < order.len() {
        for (v, _) in g.outgoing(order[head])? {
            if !std::mem::replace(&mut seen[v.index()], true) {
                order.push(v)
            }
        }
        head += 1;
    }
    Ok(order)
}

/// DFS preorder. O(V + E_reachable) time, O(V) space for constant-sized row iterators.
pub fn dfs(g: &(impl Vertices + Outgoing), start: VertexId) -> Result<Vec<VertexId>, Invalid> {
    let mut stack = vec![g.outgoing(start)?];
    let mut seen = vec![false; g.len()];
    seen[start.index()] = true;
    let mut order = vec![start];
    while let Some(row) = stack.last_mut() {
        if let Some((v, _)) = row.next() {
            if !std::mem::replace(&mut seen[v.index()], true) {
                order.push(v);
                stack.push(g.outgoing(v)?);
            }
        } else {
            stack.pop();
        }
    }
    Ok(order)
}
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("directed cycle")]
pub struct Cycle;
pub(crate) fn indegrees(g: &(impl Vertices + Outgoing)) -> Vec<usize> {
    let mut remaining = vec![0; g.len()];
    for u in g.vertices() {
        for (v, _) in g.outgoing(u).expect("vertex from graph") {
            remaining[v.index()] += 1
        }
    }
    remaining
}

/// Kahn's algorithm over all components. O(V + E) time and O(V) space.
pub fn topological(g: &(impl Vertices + Outgoing)) -> Result<Vec<VertexId>, Cycle> {
    let mut remaining = indegrees(g);
    // The unprocessed suffix of the output is Kahn's FIFO queue.
    let mut order = Vec::with_capacity(g.len());
    order.extend(g.vertices().filter(|v| remaining[v.index()] == 0));
    let mut head = 0;
    while head < order.len() {
        let u = order[head];
        head += 1;
        for (v, _) in g.outgoing(u).expect("vertex from graph") {
            remaining[v.index()] -= 1;
            if remaining[v.index()] == 0 {
                order.push(v)
            }
        }
    }
    if order.len() == g.len() {
        Ok(order)
    } else {
        Err(Cycle)
    }
}

/// Includes loops and disconnected cycles. O(V + E) time and O(V) space.
pub fn has_cycle(g: &(impl Vertices + Outgoing)) -> bool {
    topological(g).is_err()
}
