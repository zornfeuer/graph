use super::Row;
use crate::{Data, Grow, Invalid, Outgoing, VertexId, Vertices};

struct Node<V, E> {
    value: V,
    row: Row<E>,
}

/// A vertex value and its outgoing row share one node.
pub struct Embedded<V, E> {
    nodes: Vec<Node<V, E>>,
}

impl<V, E> Default for Embedded<V, E> {
    fn default() -> Self {
        Self { nodes: vec![] }
    }
}

impl<V, E> Embedded<V, E> {
    pub(super) fn edge_count(&self) -> usize {
        self.nodes.iter().map(|node| node.row.len()).sum()
    }
    pub(super) fn into_rows(self) -> impl ExactSizeIterator<Item = (V, Row<E>)> {
        self.nodes.into_iter().map(|node| (node.value, node.row))
    }
}

impl<V, E> Grow for Embedded<V, E> {
    fn add_vertex(&mut self, value: V) -> VertexId {
        let id = VertexId::from_index(self.len());
        self.nodes.push(Node {
            value,
            row: Vec::new(),
        });
        id
    }
    fn add_edge(&mut self, a: VertexId, b: VertexId, data: E) -> Result<(), Invalid> {
        if b.index() >= self.len() {
            return Err(Invalid(b));
        }
        self.nodes
            .get_mut(a.index())
            .ok_or(Invalid(a))?
            .row
            .push((b, data));
        Ok(())
    }
}

impl<V, E> Vertices for Embedded<V, E> {
    fn len(&self) -> usize {
        self.nodes.len()
    }
}

impl<V, E> Data for Embedded<V, E> {
    type Value = V;
    fn get(&self, v: VertexId) -> Result<&V, Invalid> {
        self.nodes
            .get(v.index())
            .map(|node| &node.value)
            .ok_or(Invalid(v))
    }
    fn get_mut(&mut self, v: VertexId) -> Result<&mut V, Invalid> {
        self.nodes
            .get_mut(v.index())
            .map(|node| &mut node.value)
            .ok_or(Invalid(v))
    }
}

impl<V, E> Outgoing for Embedded<V, E> {
    type Edge = E;
    fn outgoing(&self, v: VertexId) -> Result<impl Iterator<Item = (VertexId, &E)>, Invalid> {
        let row = &self.nodes.get(v.index()).ok_or(Invalid(v))?.row;
        Ok(row.iter().map(|(id, e)| (*id, e)))
    }
}
