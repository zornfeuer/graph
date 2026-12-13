use super::Row;
use super::{Embedded, Separate};
use crate::{Data, Invalid, Outgoing, VertexId, Vertices};

/// Fixed topology with contiguous edges and one sentinel offset.
pub struct Csr<V, E> {
    values: Vec<V>,
    offsets: Vec<usize>,
    edges: Row<E>,
}

fn pack<E>(rows: impl ExactSizeIterator<Item = Row<E>>, edge_count: usize) -> (Vec<usize>, Row<E>) {
    let mut offsets = Vec::with_capacity(rows.len() + 1);
    let mut edges = Vec::with_capacity(edge_count);
    offsets.push(0);
    for row in rows {
        edges.extend(row);
        offsets.push(edges.len());
    }
    (offsets, edges)
}

impl<V, E> From<Embedded<V, E>> for Csr<V, E> {
    fn from(graph: Embedded<V, E>) -> Self {
        let mut values = Vec::with_capacity(graph.len());
        let count = graph.edge_count();
        let rows = graph.into_rows().map(|(value, row)| {
            values.push(value);
            row
        });
        let (offsets, edges) = pack(rows, count);
        Self {
            values,
            offsets,
            edges,
        }
    }
}

impl<V, E> From<Separate<V, E>> for Csr<V, E> {
    fn from(graph: Separate<V, E>) -> Self {
        let count = graph.edge_count();
        // Reuse the value buffer, but release growth slack before packing edges.
        let (mut values, rows) = graph.into_parts();
        values.shrink_to_fit();
        let (offsets, edges) = pack(rows.into_iter(), count);
        Self {
            values,
            offsets,
            edges,
        }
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
