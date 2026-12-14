//! Experimental stores. Labels survive physical relocation, handles may not.
use graph::{Csr, Grow, Separate, VertexId};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Id(pub usize, pub u32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Shift,
    Swap,
    Holes,
    Reuse,
    Generation,
    Packed,
    Hash,
    Reverse,
    Cross,
}
use Mode::*;
pub const MODES: [Mode; 9] = [
    Shift, Swap, Holes, Reuse, Generation, Packed, Hash, Reverse, Cross,
];
#[derive(Clone)]
struct Node {
    key: usize,
    id: Id,
    out: Vec<Id>,
}
const EMPTY: usize = usize::MAX;
#[derive(Clone, Default)]
struct PairIndex {
    // incoming[target][j] = (source, i), back[source][i] = j
    incoming: Vec<Vec<(Id, usize)>>,
    back: Vec<Vec<usize>>,
}
#[derive(Clone)]
pub struct Graph {
    mode: Mode,
    rows: Vec<Node>,
    map: HashMap<Id, Node>,
    keys: HashMap<usize, Id>,
    generations: Vec<u32>,
    free: Vec<usize>,
    positions: Vec<usize>,
    reverse: Vec<Vec<Id>>,
    pairs: PairIndex,
}
impl Graph {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            rows: vec![],
            map: HashMap::new(),
            keys: HashMap::new(),
            generations: vec![],
            free: vec![],
            positions: vec![],
            reverse: vec![],
            pairs: PairIndex::default(),
        }
    }
    pub fn id(&self, key: usize) -> Id {
        self.keys[&key]
    }
    fn position(&self, id: Id) -> usize {
        if self.mode == Packed {
            self.positions[id.0]
        } else {
            id.0
        }
    }
    fn node(&self, id: Id) -> &Node {
        if self.mode == Hash {
            &self.map[&id]
        } else {
            &self.rows[self.position(id)]
        }
    }
    fn row(&mut self, id: Id) -> &mut Vec<Id> {
        let i = self.position(id);
        if self.mode == Hash {
            &mut self.map.get_mut(&id).unwrap().out
        } else {
            &mut self.rows[i].out
        }
    }
    pub fn valid(&self, id: Id) -> bool {
        if self.mode == Hash {
            return self.map.contains_key(&id);
        }
        let i = if self.mode == Packed {
            self.positions.get(id.0).copied().unwrap_or(EMPTY)
        } else {
            id.0
        };
        self.rows
            .get(i)
            .is_some_and(|n| n.key != EMPTY && n.id == id)
    }
    pub fn add(&mut self, key: usize) -> Id {
        assert_ne!(key, EMPTY);
        let slot = if self.mode == Hash {
            key
        } else {
            self.free.pop().unwrap_or(if self.mode == Packed {
                self.positions.len()
            } else {
                self.rows.len()
            })
        };
        let generation = if matches!(self.mode, Generation | Packed | Reverse | Cross) {
            if slot == self.generations.len() {
                self.generations.push(0)
            }
            self.generations[slot]
        } else {
            0
        };
        let id = Id(slot, generation);
        let node = Node {
            key,
            id,
            out: vec![],
        };
        if self.mode == Hash {
            assert!(self.map.insert(id, node).is_none());
            return id;
        }
        assert!(self.keys.insert(key, id).is_none());
        if self.mode == Packed {
            if slot == self.positions.len() {
                self.positions.push(EMPTY)
            }
            self.positions[slot] = self.rows.len();
            self.rows.push(node);
        } else if slot == self.rows.len() {
            self.rows.push(node);
            if self.mode == Reverse {
                self.reverse.push(vec![])
            }
            if self.mode == Cross {
                self.pairs.incoming.push(vec![]);
                self.pairs.back.push(vec![])
            }
        } else {
            self.rows[slot] = node
        }
        id
    }
    pub fn resolve(&self, k: usize) -> Id {
        if self.mode == Hash {
            Id(k, 0)
        } else {
            self.id(k)
        }
    }
    pub fn edge(&mut self, a: usize, b: usize) {
        let (u, v) = (self.resolve(a), self.resolve(b));
        if self.mode == Hash {
            assert!(self.valid(v))
        }
        if self.mode == Reverse {
            self.reverse[v.0].push(u)
        }
        if self.mode == Cross {
            let p = &mut self.pairs;
            p.back[u.0].push(p.incoming[v.0].len());
            p.incoming[v.0].push((u, self.rows[u.0].out.len()));
        }
        self.row(u).push(v);
    }
    fn unlink(&mut self, u: Id, i: usize) {
        let p = &mut self.pairs;
        let out = &mut self.rows[u.0].out;
        let v = out.swap_remove(i);
        let j = p.back[u.0].swap_remove(i);
        if i < out.len() {
            p.incoming[out[i].0][p.back[u.0][i]].1 = i
        }
        let inc = &mut p.incoming[v.0];
        inc.swap_remove(j);
        if let Some(&(w, k)) = inc.get(j) {
            p.back[w.0][k] = j
        }
    }
    fn disconnect(&mut self, id: Id) {
        let s = id.0;
        if self.mode == Cross {
            while let Some(i) = self.rows[s].out.len().checked_sub(1) {
                self.unlink(id, i)
            }
            while let Some(&(u, i)) = self.pairs.incoming[s].last() {
                self.unlink(u, i)
            }
        } else {
            while let Some(v) = self.rows[s].out.pop() {
                remove_one(&mut self.reverse[v.0], id)
            }
            while let Some(u) = self.reverse[s].pop() {
                remove_one(&mut self.rows[u.0].out, id)
            }
        }
    }
    pub fn delete(&mut self, key: usize) {
        if self.mode == Hash {
            let id = Id(key, 0);
            assert!(self.map.remove(&id).is_some());
            for n in self.map.values_mut() {
                n.out.retain(|v| *v != id)
            }
            return;
        }
        let id = self.keys.remove(&key).unwrap();
        let s = id.0;
        let last = self.rows.len() - 1;
        match self.mode {
            Shift | Swap => {
                if self.mode == Shift {
                    self.rows.remove(s);
                } else {
                    self.rows.swap_remove(s);
                }
                let end = if self.mode == Shift {
                    last
                } else {
                    last.min(s + 1)
                };
                for i in s..end {
                    let n = &mut self.rows[i];
                    n.id = Id(i, 0);
                    *self.keys.get_mut(&n.key).unwrap() = n.id
                }
            }
            _ => {
                if matches!(self.mode, Reverse | Cross) {
                    self.disconnect(id)
                }
                if self.mode == Packed {
                    let i = self.positions[s];
                    self.rows.swap_remove(i);
                    self.positions[s] = EMPTY;
                    if i < last {
                        self.positions[self.rows[i].id.0] = i
                    }
                } else {
                    self.rows[s].key = EMPTY;
                    self.rows[s].out = vec![]
                }
                if self.mode == Reuse {
                    self.free.push(s)
                } else if self.mode != Holes
                    && let Some(next) = self.generations[s].checked_add(1)
                {
                    self.generations[s] = next;
                    self.free.push(s)
                }
                if matches!(self.mode, Reverse | Cross) {
                    return;
                }
            }
        }
        for node in &mut self.rows {
            node.out.retain_mut(|v| {
                if *v == id {
                    return false;
                }
                if self.mode == Shift && v.0 > s {
                    v.0 -= 1
                } else if self.mode == Swap && v.0 == last {
                    v.0 = s
                }
                true
            })
        }
    }
    fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.rows
            .iter()
            .filter(|n| n.key != EMPTY)
            .chain(self.map.values())
    }
    pub fn snapshot(&self) -> Vec<(usize, Vec<usize>)> {
        let mut rows: Vec<_> = self
            .nodes()
            .map(|n| {
                let mut edges: Vec<_> = n
                    .out
                    .iter()
                    .map(|&v| {
                        assert!(self.valid(v));
                        self.node(v).key
                    })
                    .collect();
                edges.sort_unstable();
                (n.key, edges)
            })
            .collect();
        rows.sort_unstable();
        rows
    }
    pub fn scan(&self) -> usize {
        self.nodes().map(|n| n.out.len()).sum()
    }
    pub fn labels(&self, ids: &[Id]) -> Vec<usize> {
        ids.iter().map(|&v| self.node(v).key).collect()
    }
    pub fn walk(&self, dfs: bool) -> Vec<Id> {
        let mut seen = vec![false; self.rows.len()];
        let mut set = HashSet::new();
        let mut visit = |v| {
            if self.mode == Hash {
                set.insert(v)
            } else {
                !std::mem::replace(&mut seen[self.position(v)], true)
            }
        };
        let start = self.resolve(0);
        visit(start);
        let mut order = vec![start];
        if dfs {
            let mut stack = vec![self.node(start).out.iter()];
            while let Some(row) = stack.last_mut() {
                if let Some(&v) = row.next() {
                    if visit(v) {
                        order.push(v);
                        stack.push(self.node(v).out.iter())
                    }
                } else {
                    stack.pop();
                }
            }
        } else {
            let mut i = 0;
            while i < order.len() {
                for &v in &self.node(order[i]).out {
                    if visit(v) {
                        order.push(v)
                    }
                }
                i += 1
            }
        }
        order
    }
    pub fn topo(&self) -> Option<Vec<Id>> {
        let mut counts = vec![0usize; self.rows.len()];
        let mut map = HashMap::new();
        let mut change = |v, delta: isize| {
            let c = if self.mode == Hash {
                map.entry(v).or_insert(0usize)
            } else {
                &mut counts[self.position(v)]
            };
            *c = c.checked_add_signed(delta).unwrap();
            *c
        };
        for n in self.nodes() {
            for &v in &n.out {
                change(v, 1);
            }
        }
        let mut order: Vec<_> = self
            .nodes()
            .filter(|n| change(n.id, 0) == 0)
            .map(|n| n.id)
            .collect();
        let mut i = 0;
        while i < order.len() {
            for &v in &self.node(order[i]).out {
                if change(v, -1) == 0 {
                    order.push(v)
                }
            }
            i += 1
        }
        (i == self.keys.len() + self.map.len()).then_some(order)
    }
    // Batch rebuild for array stores. Source remains readable during conversion.
    pub fn rebuild(&self, deleted: &HashSet<usize>) -> Self {
        assert_ne!(self.mode, Hash);
        let mut g = Self::new(Swap);
        let mut ids = vec![None; self.rows.len()];
        for n in self.nodes() {
            if !deleted.contains(&n.key) {
                ids[self.position(n.id)] = Some(g.add(n.key))
            }
        }
        for n in self.nodes() {
            if let Some(u) = ids[self.position(n.id)] {
                g.rows[u.0]
                    .out
                    .extend(n.out.iter().filter_map(|&v| ids[self.position(v)]))
            }
        }
        g
    }
    pub fn freeze(&self) -> (Csr<usize, ()>, HashMap<usize, VertexId>) {
        let mut g = Separate::default();
        let mut keys = HashMap::new();
        for n in self.nodes() {
            keys.insert(n.key, g.add_vertex(n.key));
        }
        for n in self.nodes() {
            for &v in &n.out {
                g.add_edge(keys[&n.key], keys[&self.node(v).key], ())
                    .unwrap()
            }
        }
        (Csr::from(g), keys)
    }
}
fn remove_one(row: &mut Vec<Id>, id: Id) {
    let i = row.iter().position(|&v| v == id).unwrap();
    row.swap_remove(i);
}

pub fn fixture(mode: Mode, n: usize) -> Graph {
    let mut g = Graph::new(mode);
    for k in 0..n {
        g.add(k);
    }
    connect(&mut g, n);
    g
}
fn connect(g: &mut Graph, n: usize) {
    for i in 1..n / 2 {
        g.edge(0, i)
    }
    for i in n / 2..n {
        attach(g, i, n)
    }
}
fn attach(g: &mut Graph, i: usize, n: usize) {
    g.edge(0, i);
    g.edge(1 + i * 31 % (n / 2 - 1), i);
}
pub fn churn(g: &mut Graph, n: usize, count: usize) {
    for i in 0..count {
        let k = n / 2 + (i * 73 + 17) % (n / 2);
        g.delete(k);
        g.add(k);
        attach(g, k, n)
    }
}
pub fn fragmented(n: usize, s: usize, pattern: &str) -> Graph {
    let mut g = Graph::new(Holes);
    let mut slots: Vec<_> = (0..s).collect();
    if pattern == "random" {
        let mut seed = 42u64;
        for i in (1..s).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            slots.swap(i, seed as usize % (i + 1))
        }
        slots.truncate(n);
        slots.sort_unstable();
    } else if pattern == "even" {
        slots = (0..n).map(|k| k * s / n).collect()
    }
    // Prepare holes directly to avoid timing a quadratic setup.
    let mut k = 0;
    for i in 0..s {
        if k < n && slots[k] == i {
            g.add(k);
            k += 1
        } else {
            g.rows.push(Node {
                key: EMPTY,
                id: Id(i, 0),
                out: vec![],
            })
        }
    }
    connect(&mut g, n);
    g
}
