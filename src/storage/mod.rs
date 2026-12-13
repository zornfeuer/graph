mod csr;
mod embedded;
mod separate;

pub use csr::Csr;
pub use embedded::Embedded;
pub use separate::Separate;

use crate::VertexId;
type Row<E> = Vec<(VertexId, E)>;
