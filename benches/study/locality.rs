use super::common::Case;
use criterion::{BatchSize, BenchmarkGroup, Criterion, measurement::WallTime};
use graph::{
    algorithms::{bfs, dfs, topological},
    schedule::critical_path,
    *,
};
use std::hint::black_box;

type Group<'a> = BenchmarkGroup<'a, WallTime>;

struct Input<'a> {
    case: &'a Case,
    // The same logical IDs, edge order and probes survive each permutation.
    physical: Vec<VertexId>,
    logical: Vec<usize>,
    probes: Vec<VertexId>,
}
impl<'a> Input<'a> {
    fn new(case: &'a Case, order: &str) -> Self {
        let mut logical: Vec<_> = (0..case.n).collect();
        match order {
            "natural" => {}
            "topological" => {
                let g = case.build::<0, 0, Separate<_, _>>();
                logical = topological(&g)
                    .unwrap()
                    .into_iter()
                    .map(VertexId::index)
                    .collect();
            }
            "random" => {
                let mut seed = 137u64;
                for i in (1..case.n).rev() {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    logical.swap(i, seed as usize % (i + 1));
                }
            }
            _ => unreachable!(),
        }
        let mut physical = vec![VertexId::from_index(0); case.n];
        for (i, &u) in logical.iter().enumerate() {
            physical[u] = VertexId::from_index(i)
        }
        let probes = case.probes.iter().map(|u| physical[u.index()]).collect();
        Self {
            case,
            physical,
            logical,
            probes,
        }
    }
    fn build<const P: usize, G: Default + Grow<Value = [u8; P], Edge = ()>>(&self) -> G {
        let mut g = G::default();
        for &u in &self.logical {
            g.add_vertex([(u % 7 + 1) as u8; P]);
        }
        for &(u, v) in &self.case.edges {
            g.add_edge(self.physical[u.index()], self.physical[v.index()], ())
                .unwrap();
        }
        g
    }
}
fn reads<const P: usize>(
    b: &mut Group,
    name: &str,
    input: &Input,
    g: &(impl Vertices + Outgoing + Data<Value = [u8; P]>),
    full: bool,
) {
    let root = input.physical[0];
    b.bench_function(format!("topo/{name}"), |b| {
        b.iter(|| topological(black_box(g)).unwrap())
    });
    b.bench_function(format!("scan/{name}"), |b| {
        b.iter(|| {
            let g = black_box(g);
            let mut sum = 0usize;
            for u in g.vertices() {
                for (v, _) in g.outgoing(u).unwrap() {
                    sum = sum.wrapping_add(v.index());
                }
            }
            sum
        })
    });
    if !full {
        return;
    }
    b.bench_function(format!("headers/{name}"), |b| {
        b.iter(|| {
            let g = black_box(g);
            for u in g.vertices() {
                let _ = black_box(g.outgoing(u).unwrap());
            }
        })
    });
    b.bench_function(format!("random/{name}"), |b| {
        b.iter(|| {
            let g = black_box(g);
            for &u in &input.probes {
                let _ = black_box(g.outgoing(u).unwrap());
            }
        })
    });
    b.bench_function(format!("bfs/{name}"), |b| {
        b.iter(|| bfs(black_box(g), root).unwrap())
    });
    b.bench_function(format!("dfs/{name}"), |b| {
        b.iter(|| dfs(black_box(g), root).unwrap())
    });
    // A zero-byte vertex has no duration to load. Do not substitute a different workload.
    if P > 0 {
        b.bench_function(format!("mixed/{name}"), |b| {
            b.iter(|| {
                let g = black_box(g);
                let mut sum = 0usize;
                for u in g.vertices() {
                    sum = sum.wrapping_add(g.get(u).unwrap()[0] as usize);
                    for (v, _) in g.outgoing(u).unwrap() {
                        sum = sum.wrapping_add(v.index());
                    }
                }
                sum
            })
        });
        b.bench_function(format!("critical/{name}"), |b| {
            b.iter(|| critical_path(black_box(g), |v| u64::from(v[0])).unwrap())
        });
    }
}
fn run<const P: usize>(c: &mut Criterion, input: &Input, order: &str, full: bool) {
    let mut b = c.benchmark_group(format!("study-{}-{P}-{order}", input.case.n));
    let a = input.build::<P, Embedded<_, _>>();
    let s = input.build::<P, Separate<_, _>>();
    assert_eq!(topological(&a), topological(&s));
    reads(&mut b, "embedded", input, &a, full);
    reads(&mut b, "separate", input, &s, full);
    if P == 256 && input.case.n == 8192 && order == "natural" {
        b.bench_function("freeze/embedded", |b| {
            b.iter_batched(
                || input.build::<P, Embedded<_, _>>(),
                Csr::from,
                BatchSize::PerIteration,
            )
        });
        b.bench_function("freeze/separate", |b| {
            b.iter_batched(
                || input.build::<P, Separate<_, _>>(),
                Csr::from,
                BatchSize::PerIteration,
            )
        });
        b.bench_function("build/csr", |b| {
            b.iter_batched(
                || (),
                |()| Csr::from(black_box(input).build::<P, Separate<_, _>>()),
                BatchSize::PerIteration,
            )
        });
        reads(&mut b, "csr", input, &Csr::from(s), full);
    }
}
pub fn study(c: &mut Criterion) {
    for n in [256, 2048, 8192, 32768, 131072] {
        let case = Case::new("sparse", n);
        let natural = Input::new(&case, "natural");
        if n == 8192 {
            run::<0>(c, &natural, "natural", true);
            run::<16>(c, &natural, "natural", false);
            run::<32>(c, &natural, "natural", false);
            run::<64>(c, &natural, "natural", false);
            run::<128>(c, &natural, "natural", false);
            run::<512>(c, &natural, "natural", false);
            run::<1024>(c, &natural, "natural", true);
            for order in ["topological", "random"] {
                let input = Input::new(&case, order);
                run::<256>(c, &input, order, true);
            }
        }
        run::<8>(c, &natural, "natural", n == 8192);
        run::<256>(c, &natural, "natural", n == 8192);
    }
}
