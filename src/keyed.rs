use crate::{Grow, Invalid, VertexId};
use std::{
    collections::{HashMap, hash_map::Entry},
    hash::Hash,
};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum KeyError {
    #[error("duplicate key")]
    Duplicate,
    #[error("unknown key")]
    Missing,
}

/// Unique external keys. Duplicate insertion leaves the graph unchanged.
pub struct KeyedGraph<K, G> {
    keys: HashMap<K, VertexId>,
    graph: G,
}

impl<K, G: Default> Default for KeyedGraph<K, G> {
    fn default() -> Self {
        Self {
            keys: HashMap::new(),
            graph: G::default(),
        }
    }
}

impl<K, G> KeyedGraph<K, G> {
    pub fn graph(&self) -> &G {
        &self.graph
    }
    pub fn into_inner(self) -> G {
        self.graph
    }
}

impl<K: Eq + Hash, G> KeyedGraph<K, G> {
    pub fn resolve<Q: Hash + Eq + ?Sized>(&self, key: &Q) -> Result<VertexId, KeyError>
    where
        K: std::borrow::Borrow<Q>,
    {
        self.keys.get(key).copied().ok_or(KeyError::Missing)
    }
}

impl<K: Eq + Hash, G: Grow> KeyedGraph<K, G> {
    pub fn insert(&mut self, key: K, value: G::Value) -> Result<VertexId, KeyError> {
        match self.keys.entry(key) {
            Entry::Occupied(_) => Err(KeyError::Duplicate),
            Entry::Vacant(slot) => Ok(*slot.insert(self.graph.add_vertex(value))),
        }
    }
}

impl<K, G: Grow> KeyedGraph<K, G> {
    pub fn add_edge(&mut self, a: VertexId, b: VertexId, e: G::Edge) -> Result<(), Invalid> {
        self.graph.add_edge(a, b, e)
    }
}
