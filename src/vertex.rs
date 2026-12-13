/// Dense, graph-local index. Stable across insertion and freezing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct VertexId(usize);

impl VertexId {
    /// Unchecked graph-local index. Membership is checked on access.
    pub const fn from_index(index: usize) -> Self {
        Self(index)
    }
    pub const fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("unknown vertex {0:?}")]
pub struct Invalid(pub VertexId);
