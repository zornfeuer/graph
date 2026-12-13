use graph::Csr;
use graph::{Embedded, Grow, Separate, VertexId, algorithms::*};
fn id(i: usize) -> VertexId {
    VertexId::from_index(i)
}

#[test]
fn components() {
    let mut g = Separate::default();
    for i in 0..5 {
        g.add_vertex(i);
    }
    for i in 0..2 {
        g.add_edge(id(i), id(i + 1), ()).unwrap()
    }
    assert_eq!(bfs(&g, id(0)).unwrap(), [id(0), id(1), id(2)]);
    g.add_edge(id(4), id(4), ()).unwrap();
    assert!(has_cycle(&g));
    assert_eq!(dfs(&g, id(3)).unwrap(), [id(3)]);
}

#[test]
fn empty_and_deep() {
    let mut g = Embedded::<(), ()>::default();
    assert_eq!(topological(&g), Ok(vec![]));
    assert!(dfs(&g, id(0)).is_err());
    for i in 0..50_000 {
        g.add_vertex(());
        if i > 0 {
            g.add_edge(id(i - 1), id(i), ()).unwrap()
        }
    }
    let g = Csr::from(g);
    assert_eq!(dfs(&g, id(0)).unwrap(), bfs(&g, id(0)).unwrap());
}

#[test]
fn branch_order() {
    let mut g = Separate::default();
    for _ in 0..5 {
        g.add_vertex(());
    }
    for (a, b) in [(0, 2), (0, 1), (2, 3), (3, 0), (1, 4)] {
        g.add_edge(id(a), id(b), ()).unwrap()
    }
    assert_eq!(bfs(&g, id(0)).unwrap(), [0, 2, 1, 3, 4].map(id));
    assert_eq!(dfs(&g, id(0)).unwrap(), [0, 2, 3, 1, 4].map(id));
}
