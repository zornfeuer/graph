use super::Row;
use super::{Embedded, Separate};
use crate::{Data, Invalid, Outgoing, VertexId, Vertices};

/// Fixed topology with contiguous edges and one sentinel offset.
pub struct Csr<V, E> {
    values: Vec<V>,
    offsets: Vec<usize>,
    edges: Row<E>,
}

impl<V, E> Csr<V, E> {
    fn pack(n: usize, m: usize, rows: impl Iterator<Item = (V, Row<E>)>) -> Self {
        let mut g = Self {
            values: Vec::with_capacity(n),
            offsets: Vec::with_capacity(n + 1),
            edges: Vec::with_capacity(m),
        };
        g.offsets.push(0);
        for (v, row) in rows {
            g.values.push(v);
            g.edges.extend(row);
            g.offsets.push(g.edges.len())
        }
        g
    }
}

impl<V, E> From<Embedded<V, E>> for Csr<V, E> {
    fn from(graph: Embedded<V, E>) -> Self {
        Self::pack(graph.len(), graph.edge_count(), graph.into_rows())
    }
}

impl<V, E> From<Separate<V, E>> for Csr<V, E> {
    fn from(graph: Separate<V, E>) -> Self {
        Self::pack(graph.len(), graph.edge_count(), graph.into_rows())
    }
}

impl<V, E> Vertices for Csr<V, E> {
    fn len(&self) -> usize {
        self.values.len()
    }
}

impl<V, E> Data for Csr<V, E> {
    type Value = V;
    fn get(&self, v: VertexId) -> Result<&V, Invalid> {
        self.values.get(v.index()).ok_or(Invalid(v))
    }
    fn get_mut(&mut self, v: VertexId) -> Result<&mut V, Invalid> {
        self.values.get_mut(v.index()).ok_or(Invalid(v))
    }
}

impl<V, E> Outgoing for Csr<V, E> {
    type Edge = E;
    fn outgoing(&self, v: VertexId) -> Result<impl Iterator<Item = (VertexId, &E)>, Invalid> {
        let i = v.index();
        let &start = self.offsets.get(i).ok_or(Invalid(v))?;
        let &end = self.offsets.get(i + 1).ok_or(Invalid(v))?;
        let row = &self.edges[start..end];
        Ok(row.iter().map(|(id, e)| (*id, e)))
    }
}
