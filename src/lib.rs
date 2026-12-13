#![forbid(unsafe_code)]
//! Directed graphs with interchangeable storage and stable vertex indices.

mod keyed;
mod storage;
mod traits;
mod vertex;

pub mod algorithms;
pub mod schedule;

pub use keyed::{KeyError, KeyedGraph};
pub use storage::{Csr, Embedded, Separate};
pub use traits::{Data, Grow, Outgoing, Vertices};
pub use vertex::{Invalid, VertexId};
