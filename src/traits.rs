use crate::{Invalid, VertexId};

/// Targets must belong to this graph. Iteration follows insertion order.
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

pub trait Data {
    type Value;

    fn get(&self, v: VertexId) -> Result<&Self::Value, Invalid>;
    fn get_mut(&mut self, v: VertexId) -> Result<&mut Self::Value, Invalid>;
}

pub trait Grow: Data + Outgoing {
    fn add_vertex(&mut self, value: Self::Value) -> VertexId;
    fn add_edge(&mut self, a: VertexId, b: VertexId, data: Self::Edge) -> Result<(), Invalid>;
}
