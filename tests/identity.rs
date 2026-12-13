#[path = "../benches/identity/model.rs"]
pub mod model;
use graph::{Outgoing, VertexId, algorithms};
use model::*;
use std::{hash::Hash, sync::Arc};

fn compare<K: Eq, G: Direct<K>>(input: &Input<K>, expected: &Indexed) {
    let graph: G = build(input);
    let number = |key: &K| VertexId::from_index(graph.node(key).value as usize);
    let root = VertexId::from_index(0);
    for (i, key) in input.keys.iter().enumerate() {
        let id = VertexId::from_index(i);
        assert_eq!(number(key), id);
        assert!(
            graph
                .node(key)
                .edges
                .iter()
                .map(number)
                .eq(expected.outgoing(id).unwrap().map(|(v, _)| v))
        );
    }
    assert!(
        bfs(&graph, input.key(root))
            .into_iter()
            .map(number)
            .eq(algorithms::bfs(expected, root).unwrap())
    );
    assert!(
        dfs(&graph, input.key(root))
            .into_iter()
            .map(number)
            .eq(algorithms::dfs(expected, root).unwrap())
    );
    let order = graph.topological().unwrap();
    let mut pos = vec![None; input.case.n];
    for (i, k) in order.iter().enumerate() {
        assert!(pos[number(k).index()].replace(i).is_none());
    }
    assert!(pos.iter().all(Option::is_some));
    for (a, b) in &input.case.edges {
        assert!(pos[a.index()] < pos[b.index()]);
    }
}

fn check<K: Hash + Ord + Clone>(input: Input<K>) {
    let expected = indexed(&input.case);
    let g = keyed(&input);
    let root = g.resolve(&input.keys[0]).unwrap();
    let view = ExternalRows {
        graph: &g,
        names: &input.keys,
    };
    for (i, key) in input.keys.iter().enumerate() {
        let id = VertexId::from_index(i);
        assert_eq!(g.resolve(key), Ok(id));
        assert!(
            view.outgoing(id)
                .unwrap()
                .eq(expected.outgoing(id).unwrap())
        );
    }
    assert_eq!(
        algorithms::bfs(&view, root),
        algorithms::bfs(&expected, root)
    );
    compare::<_, Hashed<_>>(&input, &expected);
    compare::<_, Tree<_>>(&input, &expected);
}

#[test]
fn same_topology_and_traversals() {
    check(Input::new(|i| i as u64, Clone::clone));
    check(Input::new(sparse, Clone::clone));
    check(Input::new(short, Clone::clone));
    check(Input::new(long, Clone::clone));
    check(Input::new(shared, |s| Arc::from(s.as_ref())));
    check(Input::new(composite, Clone::clone));
}

fn check_cycle<G: Direct<u64>>() {
    let mut g = G::default();
    assert!(g.topological().unwrap().is_empty());
    for k in [10, 30, 50] {
        g.insert_vertex(k, k);
    }
    g.connect(&10, &30);
    g.connect(&10, &30);
    assert_eq!(g.topological().unwrap().len(), 3);
    g.connect(&50, &50);
    assert!(g.topological().is_err());
    assert_eq!(bfs(&g, &10), [&10, &30]);
    assert_eq!(dfs(&g, &50), [&50]);
}

#[test]
fn associative_cycles() {
    check_cycle::<Hashed<u64>>();
    check_cycle::<Tree<u64>>();
}
