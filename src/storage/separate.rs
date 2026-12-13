use super::Row;
use crate::{Data, Grow, Invalid, Outgoing, VertexId, Vertices};

/// Vertex values and outgoing rows occupy parallel arrays.
pub struct Separate<V, E> {
    values: Vec<V>,
    rows: Vec<Row<E>>,
}

impl<V, E> Default for Separate<V, E> {
    fn default() -> Self {
        Self {
            values: vec![],
            rows: vec![],
        }
    }
}

impl<V, E> Separate<V, E> {
    pub(super) fn edge_count(&self) -> usize {
        self.rows.iter().map(Vec::len).sum()
    }
    pub(super) fn into_rows(self) -> impl Iterator<Item = (V, Row<E>)> {
        self.values.into_iter().zip(self.rows)
    }
}

impl<V, E> Grow for Separate<V, E> {
    fn add_vertex(&mut self, value: V) -> VertexId {
        let id = VertexId::from_index(self.len());
        self.values.push(value);
        self.rows.push(Vec::new());
        id
    }
    fn add_edge(&mut self, a: VertexId, b: VertexId, data: E) -> Result<(), Invalid> {
        if b.index() >= self.len() {
            return Err(Invalid(b));
        }
        self.rows
            .get_mut(a.index())
            .ok_or(Invalid(a))?
            .push((b, data));
        Ok(())
    }
}

impl<V, E> Vertices for Separate<V, E> {
    fn len(&self) -> usize {
        self.values.len()
    }
}

impl<V, E> Data for Separate<V, E> {
    type Value = V;
    fn get(&self, v: VertexId) -> Result<&V, Invalid> {
        self.values.get(v.index()).ok_or(Invalid(v))
    }
    fn get_mut(&mut self, v: VertexId) -> Result<&mut V, Invalid> {
        self.values.get_mut(v.index()).ok_or(Invalid(v))
    }
}

impl<V, E> Outgoing for Separate<V, E> {
    type Edge = E;
    fn outgoing(&self, v: VertexId) -> Result<impl Iterator<Item = (VertexId, &E)>, Invalid> {
        let row = self.rows.get(v.index()).ok_or(Invalid(v))?;
        Ok(row.iter().map(|(id, e)| (*id, e)))
    }
}
