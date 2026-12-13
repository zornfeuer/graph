use crate::{Invalid, VertexId};

/// Reject invalid sources. All targets must be valid IDs in this graph.
/// Repeated reads of unchanged topology must yield the same edges. Iteration follows insertion order.
pub trait Outgoing {
    type Edge;

    fn outgoing(
        &self,
        v: VertexId,
    ) -> Result<impl Iterator<Item = (VertexId, &Self::Edge)>, Invalid>;
}

/// Exactly the dense interval 0..len, without holes.
pub trait Vertices {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn vertices(&self) -> impl ExactSizeIterator<Item = VertexId> {
        (0..self.len()).map(VertexId::from_index)
    }
}

/// Both accessors must accept every ID returned by Vertices.
pub trait Data {
    type Value;

    fn get(&self, v: VertexId) -> Result<&Self::Value, Invalid>;
    fn get_mut(&mut self, v: VertexId) -> Result<&mut Self::Value, Invalid>;
}

/// Append-only multigraph. Existing IDs stay valid. Invalid endpoints must
/// leave the graph unchanged. Loops and parallel edges are retained.
pub trait Grow: Data + Outgoing {
    fn add_vertex(&mut self, value: Self::Value) -> VertexId;
    fn add_edge(&mut self, a: VertexId, b: VertexId, data: Self::Edge) -> Result<(), Invalid>;
}
