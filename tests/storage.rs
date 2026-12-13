use graph::{Csr, Data, Embedded, Grow, Invalid, Outgoing, Separate, VertexId, Vertices};

struct Payload(u32);

fn check_rows(g: &mut (impl Data<Value = Payload> + Outgoing<Edge = Payload> + Vertices)) {
    let a = VertexId::from_index(0);
    let b = VertexId::from_index(1);
    let bad = VertexId::from_index(g.len());
    assert_eq!(g.len(), 2);
    assert!(g.get_mut(bad).is_err());
    assert!(g.outgoing(bad).is_err());
    g.get_mut(b).unwrap().0 += 1;
    assert_eq!(g.outgoing(b).unwrap().count(), 0);
    let edges: Vec<_> = g
        .outgoing(a)
        .unwrap()
        .map(|(id, data)| (id, data.0))
        .collect();
    assert_eq!(edges, [(b, 1), (a, 2), (b, 3)]);
}

fn check_conversion<
    G: Grow<Value = Payload, Edge = Payload> + Vertices + Into<Csr<Payload, Payload>>,
>(
    mut g: G,
) {
    let a = g.add_vertex(Payload(10));
    let b = g.add_vertex(Payload(20));
    let bad = VertexId::from_index(usize::MAX);
    assert_eq!(g.add_edge(a, bad, Payload(0)), Err(Invalid(bad)));
    assert_eq!(g.add_edge(bad, a, Payload(0)), Err(Invalid(bad)));
    for (to, weight) in [(b, 1), (a, 2), (b, 3)] {
        g.add_edge(a, to, Payload(weight)).unwrap();
    }
    check_rows(&mut g);
    let mut frozen = g.into();
    assert_eq!(frozen.get(a).unwrap().0, 10);
    assert_eq!(frozen.get(b).unwrap().0, 21);
    check_rows(&mut frozen);
    assert_eq!(frozen.get(b).unwrap().0, 22);
}

#[test]
fn freezing_preserves_payloads_and_row_order() {
    check_conversion(Embedded::default());
    check_conversion(Separate::default());
}

#[test]
fn empty_csr_has_no_valid_row() {
    for g in [
        Csr::from(Embedded::<(), ()>::default()),
        Csr::from(Separate::default()),
    ] {
        assert!(g.is_empty());
        assert_eq!(g.vertices().count(), 0);
        for index in [0, usize::MAX] {
            assert!(g.outgoing(VertexId::from_index(index)).is_err());
        }
    }
}
