//! Bench-only backends. No ID table is built for either associative graph.
#[path = "../common/mod.rs"]
pub mod common;

use common::Case;
use graph::{Grow, KeyedGraph, Separate, VertexId, algorithms::Cycle};
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::sync::Arc;

pub const N: usize = 4096;
pub type Indexed = Separate<u64, ()>;
pub type Keyed<K> = KeyedGraph<K, Indexed>;
pub type Composite = (u64, u64, u64, u64);

pub fn sparse(i: usize) -> u64 {
    (i as u64).wrapping_mul(0x9e3779b97f4a7c15)
}
pub fn composite(i: usize) -> Composite {
    (sparse(i), sparse(i + 1), sparse(i + 2), sparse(i + 3))
}
pub fn short(i: usize) -> String {
    format!("{i:08x}")
}
pub fn long(i: usize) -> String {
    format!("{i:0128x}")
}
pub fn shared(i: usize) -> Arc<str> {
    long(i).into()
}

pub struct Input<K> {
    pub case: Case,
    pub keys: Vec<K>,
    // Independent graph-owned copy, including the first Arc allocation.
    pub own: fn(&K) -> K,
}
impl<K> Input<K> {
    pub fn new(make: fn(usize) -> K, own: fn(&K) -> K) -> Self {
        Self {
            case: Case::new("sparse", N),
            keys: (0..N).map(make).collect(),
            own,
        }
    }
    pub fn key(&self, v: VertexId) -> &K {
        &self.keys[v.index()]
    }
}
pub fn indexed_vertices(n: usize) -> Indexed {
    let mut g = Indexed::default();
    for i in 0..n {
        g.add_vertex(i as u64);
    }
    g
}
pub fn indexed_edges(g: &mut Indexed, c: &Case) {
    for &(a, b) in &c.edges {
        g.add_edge(a, b, ()).unwrap();
    }
}
pub fn indexed(c: &Case) -> Indexed {
    let mut g = indexed_vertices(c.n);
    indexed_edges(&mut g, c);
    g
}
pub fn keyed_vertices<K: Eq + Hash>(input: &Input<K>) -> Keyed<K> {
    let mut g = Keyed::default();
    for (i, key) in input.keys.iter().enumerate() {
        g.insert((input.own)(key), i as u64).unwrap();
    }
    g
}
pub fn keyed_edges<K: Eq + Hash>(g: &mut Keyed<K>, input: &Input<K>) {
    for &(a, b) in &input.case.edges {
        g.add_edge(
            g.resolve(input.key(a)).unwrap(),
            g.resolve(input.key(b)).unwrap(),
            (),
        )
        .unwrap();
    }
}
pub fn keyed<K: Eq + Hash>(input: &Input<K>) -> Keyed<K> {
    let mut g = keyed_vertices(input);
    keyed_edges(&mut g, input);
    g
}

pub struct Node<K> {
    pub value: u64,
    pub edges: Vec<K>,
}
pub type Hashed<K> = HashMap<K, Node<K>>;
pub type Tree<K> = BTreeMap<K, Node<K>>;

// A set for discovery and a separate degree table for Kahn, using the
// same key semantics as the backing map. Both borrow from the graph.
pub trait Direct<K>: Default {
    fn insert_vertex(&mut self, key: K, value: u64);
    fn connect(&mut self, source: &K, target: &K);
    fn node(&self, key: &K) -> &Node<K>;
    fn canonical(&self, key: &K) -> &K;
    fn discovery<'a>(&'a self) -> impl FnMut(&'a K) -> bool
    where
        K: 'a;
    fn topological(&self) -> Result<Vec<&K>, Cycle>;
}

// Only the standard collections differ. Generate the same operations for
// both without imposing Hash on tree keys or Ord on hash keys.
macro_rules! direct {
    ($map:ident, $set:ident, $($bound:ident),+) => {
        impl<K: Clone $(+ $bound)+> Direct<K> for $map<K, Node<K>> {
            fn insert_vertex(&mut self, key: K, value: u64) {
                let previous = self.insert(key, Node { value, edges: Vec::new() });
                assert!(previous.is_none());
            }

            fn connect(&mut self, source: &K, target: &K) {
                let key = self.canonical(target).clone();
                self.get_mut(source).unwrap().edges.push(key);
            }

            fn node(&self, key: &K) -> &Node<K> {
                &self[key]
            }

            fn canonical(&self, key: &K) -> &K {
                self.get_key_value(key).unwrap().0
            }

            fn discovery<'a>(&'a self) -> impl FnMut(&'a K) -> bool where K: 'a {
                let mut seen = std::collections::$set::new();
                move |key| seen.insert(key)
            }

            fn topological(&self) -> Result<Vec<&K>, Cycle> {
                let mut degree: $map<&K, usize> = self.keys().map(|k| (k, 0)).collect();
                for node in self.values() {
                    for v in &node.edges {
                        *degree.get_mut(v).unwrap() += 1;
                    }
                }
                let mut order = Vec::with_capacity(self.len());
                order.extend(degree.iter().filter_map(|(&k, &d)| (d == 0).then_some(k)));
                let mut head = 0;
                while head < order.len() {
                    for v in &self[order[head]].edges {
                        let left = degree.get_mut(v).unwrap();
                        *left -= 1;
                        if *left == 0 {
                            order.push(v);
                        }
                    }
                    head += 1;
                }
                if order.len() == self.len() { Ok(order) } else { Err(Cycle) }
            }
        }
    }
}
direct!(HashMap, HashSet, Eq, Hash);
direct!(BTreeMap, BTreeSet, Ord);

pub fn vertices<K, G: Direct<K>>(input: &Input<K>) -> G {
    let mut g = G::default();
    for (i, key) in input.keys.iter().enumerate() {
        g.insert_vertex((input.own)(key), i as u64);
    }
    g
}
pub fn edges<K>(g: &mut impl Direct<K>, input: &Input<K>) {
    for &(a, b) in &input.case.edges {
        g.connect(input.key(a), input.key(b));
    }
}
pub fn build<K, G: Direct<K>>(input: &Input<K>) -> G {
    let mut g = vertices(input);
    edges(&mut g, input);
    g
}
pub fn bfs<'a, K>(g: &'a impl Direct<K>, start: &K) -> Vec<&'a K> {
    let start = g.canonical(start);
    let mut discover = g.discovery();
    discover(start);
    let mut order = vec![start];
    let mut head = 0;
    while head < order.len() {
        for v in &g.node(order[head]).edges {
            if discover(v) {
                order.push(v);
            }
        }
        head += 1;
    }
    order
}
pub fn dfs<'a, K>(g: &'a impl Direct<K>, start: &K) -> Vec<&'a K> {
    let start = g.canonical(start);
    let mut discover = g.discovery();
    discover(start);
    let mut order = vec![start];
    let mut stack = vec![g.node(start).edges.iter()];
    while let Some(row) = stack.last_mut() {
        if let Some(v) = row.next() {
            if discover(v) {
                order.push(v);
                stack.push(g.node(v).edges.iter());
            }
        } else {
            stack.pop();
        }
    }
    order
}

// Control: an application asks for each row by its external name.
// The reverse index is explicit and is not part of KeyedGraph.
pub struct ExternalRows<'a, K> {
    pub graph: &'a Keyed<K>,
    pub names: &'a [K],
}
impl<K> graph::Vertices for ExternalRows<'_, K> {
    fn len(&self) -> usize {
        self.names.len()
    }
}
impl<K: Eq + Hash> graph::Outgoing for ExternalRows<'_, K> {
    type Edge = ();
    fn outgoing(
        &self,
        v: VertexId,
    ) -> Result<impl Iterator<Item = (VertexId, &())>, graph::Invalid> {
        let name = self.names.get(v.index()).ok_or(graph::Invalid(v))?;
        let id = self.graph.resolve(name).map_err(|_| graph::Invalid(v))?;
        self.graph.graph().outgoing(id)
    }
}
