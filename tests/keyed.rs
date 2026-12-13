use graph::{
    Csr, Data, Embedded, Invalid, KeyError, KeyedGraph, Outgoing, VertexId, Vertices,
    algorithms::{bfs, dfs},
};

#[test]
fn unique_keys_and_checked_ids() {
    struct Payload;
    let mut k = KeyedGraph::<String, Embedded<Payload, Payload>>::default();
    let a = k.insert("a".into(), Payload).unwrap();
    assert_eq!(k.resolve("a"), Ok(a));
    assert_eq!(k.resolve("b"), Err(KeyError::Missing));
    assert_eq!(k.insert("a".into(), Payload), Err(KeyError::Duplicate));
    assert_eq!(k.graph().len(), 1);
    let bad = VertexId::from_index(usize::MAX);
    assert_eq!(k.add_edge(bad, a, Payload), Err(Invalid(bad)));
    assert_eq!(k.add_edge(a, bad, Payload), Err(Invalid(bad)));
    let g = Csr::from(k.into_inner());
    assert!(g.get(bad).is_err() && g.outgoing(bad).is_err());
    assert!(bfs(&g, bad).is_err() && dfs(&g, bad).is_err());
    assert_eq!(dfs(&g, a).unwrap(), [a]);
}
