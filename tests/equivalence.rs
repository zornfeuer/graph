use graph::{algorithms::*, schedule::*, *};
use proptest::prelude::*;
fn id(i: usize) -> VertexId {
    VertexId::from_index(i)
}
fn check<G: Vertices + Outgoing + Data<Value = u64>>(
    g: &G,
    edges: &[(usize, usize)],
) -> (Vec<VertexId>, Vec<VertexId>, Result<u64, PlanError>) {
    let p = critical_path(g, |&v| v);
    if let Ok(plan) = &p {
        let mut sorted = plan.order.clone();
        sorted.sort();
        assert!(sorted.into_iter().eq(g.vertices()));
        let pos = |i| plan.order.iter().position(|&v| v == id(i)).unwrap();
        for &(a, b) in edges {
            assert!(pos(a) < pos(b))
        }
        assert_eq!(
            plan.makespan,
            plan.critical
                .iter()
                .map(|&v| *g.get(v).unwrap())
                .sum::<u64>()
        );
    }
    (
        bfs(g, id(0)).unwrap(),
        dfs(g, id(0)).unwrap(),
        p.map(|plan| plan.makespan),
    )
}

proptest! {
    #[test]
    fn equivalence(
        n in 1usize..24,
        raw in prop::collection::vec((0usize..100, 0usize..100), 0..90),
        dag in any::<bool>(),
    ) {
        let mut a = Embedded::default();
        let mut b = Separate::default();
        for i in 0..n {
            a.add_vertex(i as u64);
            b.add_vertex(i as u64);
        }
        let mut edges = vec![];
        for (x, y) in raw {
            let (u, v) = (x % n, y % n);
            if dag && u >= v {
                continue;
            }
            edges.push((u, v));
            a.add_edge(id(u), id(v), ()).unwrap();
            b.add_edge(id(u), id(v), ()).unwrap();
        }
        let expected = check(&a, &edges);
        if dag {
            prop_assert!(expected.2.is_ok());
        }
        assert_eq!(expected, check(&b, &edges));
        assert_eq!(expected, check(&Csr::from(a), &edges));
        assert_eq!(expected, check(&Csr::from(b), &edges));
    }
}
