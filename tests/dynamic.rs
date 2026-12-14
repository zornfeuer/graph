#[path = "../benches/dynamic/model.rs"]
pub mod model;
use graph::{Data, algorithms::bfs};
use model::*;
use proptest::prelude::*;
use std::collections::{BTreeMap, HashSet};

proptest! {
 #[test]
 fn traces(ops in prop::collection::vec((0..4u8,0..10usize,0..10usize),1..90)){
 verify_trace(ops);
 }
}
fn verify_trace(ops: Vec<(u8, usize, usize)>) {
    let mut graphs = MODES.map(Graph::new);
    let mut reference = BTreeMap::<usize, Vec<usize>>::new();
    for (op, a, b) in ops {
        match op {
            0 if reference.remove(&a).is_some() => {
                for out in reference.values_mut() {
                    out.retain(|v| *v != a)
                }
                for g in &mut graphs {
                    g.delete(a)
                }
            }
            _ if !reference.contains_key(&a) => {
                reference.insert(a, vec![]);
                for g in &mut graphs {
                    g.add(a);
                }
            }
            _ if reference.contains_key(&b) => {
                let r = reference.get_mut(&a).unwrap();
                r.push(b);
                r.sort_unstable();
                for g in &mut graphs {
                    g.edge(a, b)
                }
            }
            _ => {}
        }
        let expected: Vec<_> = reference.clone().into_iter().collect();
        let mut reach = HashSet::new();
        if reference.contains_key(&0) {
            reach.insert(0);
        }
        let mut closure = HashSet::new();
        for (&k, out) in &reference {
            for &v in out {
                closure.insert((k, v));
            }
        }
        for &k in reference.keys() {
            for &u in reference.keys() {
                for &v in reference.keys() {
                    if closure.contains(&(u, k)) && closure.contains(&(k, v)) {
                        closure.insert((u, v));
                    }
                }
            }
        }
        for &(a, b) in &closure {
            if a == 0 {
                reach.insert(b);
            }
        }
        for g in &graphs {
            assert_eq!(g.snapshot(), expected);
            for &k in reference.keys() {
                assert!(g.valid(g.resolve(k)))
            }
            let sorted = g.topo();
            assert_eq!(
                sorted.is_none(),
                reference.keys().any(|&v| closure.contains(&(v, v)))
            );
            if let Some(ids) = sorted {
                let labels = g.labels(&ids);
                assert_eq!(labels.len(), reference.len());
                for &(u, v) in &closure {
                    assert!(
                        labels.iter().position(|k| *k == u) < labels.iter().position(|k| *k == v)
                    )
                }
            }
            if !reach.is_empty() {
                for dfs in [true, false] {
                    let order = g.walk(dfs);
                    assert_eq!(order.len(), reach.len());
                    assert_eq!(g.labels(&order).into_iter().collect::<HashSet<_>>(), reach);
                }
            }
        }
    }
}
#[test]
fn handles() {
    for mode in MODES {
        let mut g = Graph::new(mode);
        let a = g.add(1);
        let b = g.add(2);
        for _ in 0..3 {
            g.edge(1, 1);
            g.edge(1, 2);
            g.edge(2, 1);
            g.edge(2, 2)
        }
        g.delete(1);
        g.add(3);
        assert_eq!(
            g.valid(a),
            matches!(mode, Mode::Reuse | Mode::Shift | Mode::Swap)
        );
        if !matches!(mode, Mode::Shift | Mode::Swap) {
            assert_eq!(g.resolve(2), b)
        }
        assert_eq!(g.snapshot(), vec![(2, vec![2, 2, 2]), (3, vec![])]);
        g.delete(2);
        g.delete(3);
        assert!(g.snapshot().is_empty())
    }
}
#[test]
fn workloads() {
    let base = fixture(Mode::Shift, 128);
    for mode in MODES {
        let mut x = fixture(mode, 128);
        churn(&mut x, 128, 256);
        assert_eq!(x.snapshot(), base.snapshot());
    }
    for pattern in ["random", "even", "tail"] {
        let x = fragmented(128, 1280, pattern);
        assert_eq!(x.snapshot(), base.snapshot());
        let (csr, keys) = x.freeze();
        assert_eq!(
            bfs(&csr, keys[&0])
                .unwrap()
                .into_iter()
                .map(|id| *csr.get(id).unwrap())
                .collect::<Vec<_>>(),
            base.labels(&base.walk(false))
        );
        let removed = HashSet::from([0, 5, 77]);
        let compact = x.rebuild(&removed);
        let mut y = base.clone();
        for k in removed {
            y.delete(k)
        }
        assert_eq!(compact.snapshot(), y.snapshot());
    }
}

#[test]
fn old_generation_never_resolves_after_reuse() {
    for mode in [Mode::Generation, Mode::Packed, Mode::Reverse, Mode::Cross] {
        let mut g = fixture(mode, 8);
        let id = g.resolve(3);
        g.delete(3);
        let replacement = g.add(3);
        assert_eq!(id.0, replacement.0);
        assert_ne!(id.1, replacement.1);
        assert!(!g.valid(id));
        assert!(g.valid(replacement));
        assert!(!g.valid(Id(usize::MAX, 0)));
    }
}
