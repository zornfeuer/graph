use super::common::Case;
use criterion::Criterion;
use graph::{Data, Outgoing, VertexId, Vertices};
use std::hint::black_box;
type Row<E> = Vec<(VertexId, E)>;

// Compile the actual implementation in a private module so both paths use
// the same allocation. The library exposes no benchmark-only accessors.
mod concrete {
    include!("../../src/storage/embedded.rs");
    pub fn dimensions<const P: usize>() -> String {
        type Entry<const N: usize> = Node<[u8; N], ()>;
        format!(
            "{P},{},{},{},{},{},{}\n",
            size_of::<Entry<P>>(),
            align_of::<Entry<P>>(),
            size_of::<Row<()>>(),
            align_of::<Row<()>>(),
            align_of::<[u8; P]>(),
            std::mem::offset_of!(Entry<P>, row)
        )
    }
    pub type Graph = Embedded<(u64, [u8; 248]), [u8; 0]>;
    #[inline(never)]
    pub fn direct_scan(g: &Graph) -> usize {
        let mut sum = 0usize;
        for node in &g.nodes {
            for (v, _) in &node.row {
                sum = sum.wrapping_add(v.index());
            }
        }
        sum
    }
    #[inline(never)]
    pub fn direct_probe(g: &Graph, ids: &[VertexId]) -> usize {
        let mut sum = 0usize;
        for id in ids {
            let node = &g.nodes[id.index()];
            sum = sum
                .wrapping_add(node.row.len())
                .wrapping_add(node.value.0 as usize);
        }
        sum
    }
}
use concrete::*;
#[inline(never)]
fn generic_scan<G: Vertices + Outgoing>(g: &G) -> usize {
    let mut sum = 0usize;
    for u in g.vertices() {
        for (v, _) in g.outgoing(u).unwrap() {
            sum = sum.wrapping_add(v.index());
        }
    }
    sum
}
#[inline(never)]
fn generic_probe<G: Data<Value = (u64, [u8; 248])> + Outgoing>(g: &G, ids: &[VertexId]) -> usize {
    let mut sum = 0usize;
    for &id in ids {
        sum = sum
            .wrapping_add(g.outgoing(id).unwrap().count())
            .wrapping_add(g.get(id).unwrap().0 as usize);
    }
    sum
}
pub fn study(c: &mut Criterion) {
    let case = Case::new("sparse", 8192);
    if let Some(path) = std::env::var_os("SIZES_CSV") {
        let mut csv = String::from(
            "payload,node_size,node_align,row_size,row_align,payload_align,row_offset\n",
        );
        csv.extend([
            dimensions::<0>(),
            dimensions::<8>(),
            dimensions::<16>(),
            dimensions::<32>(),
            dimensions::<64>(),
            dimensions::<128>(),
            dimensions::<256>(),
            dimensions::<512>(),
            dimensions::<1024>(),
        ]);
        std::fs::write(path, csv).unwrap();
    }
    let g: Graph = case.build();
    assert_eq!(g.edge_count(), case.edges.len(), "{}", case.name);
    assert_eq!(generic_scan(&g), direct_scan(&g));
    assert_eq!(
        generic_probe(&g, &case.probes),
        direct_probe(&g, &case.probes)
    );
    let mut b = c.benchmark_group("study-8192-256-codegen");
    b.bench_function("scan/direct", |b| b.iter(|| direct_scan(black_box(&g))));
    b.bench_function("scan/generic", |b| b.iter(|| generic_scan(black_box(&g))));
    b.bench_function("probe/direct", |b| {
        b.iter(|| direct_probe(black_box(&g), black_box(&case.probes)))
    });
    b.bench_function("probe/generic", |b| {
        b.iter(|| generic_probe(black_box(&g), black_box(&case.probes)))
    });
    assert_eq!(g.into_rows().len(), case.n);
}
