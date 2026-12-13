pub mod model;
use criterion::{
    BatchSize, BenchmarkGroup, Criterion, criterion_group, criterion_main, measurement::WallTime,
};
use graph::{Data, Outgoing, VertexId, algorithms};
use model::*;
use std::{hash::Hash, hint::black_box, sync::Arc, time::Duration};

type Group<'a> = BenchmarkGroup<'a, WallTime>;

fn build_ops<G>(group: &mut Group, name: &str, vertices: impl Fn() -> G, connect: impl Fn(&mut G)) {
    group.bench_function(format!("vertices/{name}"), |b| {
        b.iter_batched(|| (), |()| vertices(), BatchSize::PerIteration)
    });
    group.bench_function(format!("edges/{name}"), |b| {
        b.iter_batched_ref(
            &vertices,
            |g| connect(black_box(g)),
            BatchSize::PerIteration,
        )
    });
    group.bench_function(format!("build/{name}"), |b| {
        b.iter_batched(
            || (),
            |()| {
                let mut g = vertices();
                connect(&mut g);
                g
            },
            BatchSize::PerIteration,
        )
    });
}
fn reads(group: &mut Group, name: &str, g: &Indexed, case: &common::Case) {
    let start = VertexId::from_index(0);
    group.bench_function(format!("lookup/{name}"), |b| {
        b.iter(|| {
            let g = black_box(g);
            for &v in &case.probes {
                black_box(*g.get(v).unwrap());
            }
        })
    });
    group.bench_function(format!("neighbors/{name}"), |b| {
        b.iter(|| {
            let g = black_box(g);
            for &v in &case.probes {
                let _ = black_box(g.outgoing(v).unwrap());
            }
        })
    });
    group.bench_function(format!("bfs/{name}"), |b| {
        b.iter(|| algorithms::bfs(black_box(g), start).unwrap())
    });
    group.bench_function(format!("dfs/{name}"), |b| {
        b.iter(|| algorithms::dfs(black_box(g), start).unwrap())
    });
    group.bench_function(format!("topo/{name}"), |b| {
        b.iter(|| algorithms::topological(black_box(g)).unwrap())
    });
}

fn adapter<K: Hash + Eq>(group: &mut Group, input: &Input<K>) {
    build_ops(
        group,
        "keyed",
        || keyed_vertices(input),
        |g| keyed_edges(g, input),
    );
    group.bench_function("edges/resolved", |b| {
        b.iter_batched_ref(
            || keyed_vertices(input),
            |g| {
                let g = black_box(g);
                for &(u, v) in &input.case.edges {
                    g.add_edge(u, v, ()).unwrap();
                }
            },
            BatchSize::PerIteration,
        )
    });
    let g = keyed(input);
    reads(group, "resolved", g.graph(), &input.case);
    group.bench_function("resolve/keyed", |b| {
        b.iter(|| {
            let g = black_box(&g);
            for &v in &input.case.probes {
                black_box(g.resolve(input.key(v)).unwrap());
            }
        })
    });
    group.bench_function("lookup/keyed", |b| {
        b.iter(|| {
            let g = black_box(&g);
            for &v in &input.case.probes {
                let id = g.resolve(input.key(v)).unwrap();
                black_box(*g.graph().get(id).unwrap());
            }
        })
    });
    group.bench_function("neighbors/keyed", |b| {
        b.iter(|| {
            let g = black_box(&g);
            for &v in &input.case.probes {
                let id = g.resolve(input.key(v)).unwrap();
                let _ = black_box(g.graph().outgoing(id).unwrap());
            }
        })
    });
    group.bench_function("bfs/keyed", |b| {
        b.iter(|| {
            let g = black_box(&g);
            algorithms::bfs(g.graph(), g.resolve(black_box(&input.keys[0])).unwrap()).unwrap()
        })
    });
    group.bench_function("dfs/keyed", |b| {
        b.iter(|| {
            let g = black_box(&g);
            algorithms::dfs(g.graph(), g.resolve(black_box(&input.keys[0])).unwrap()).unwrap()
        })
    });
    let view = ExternalRows {
        graph: &g,
        names: &input.keys,
    };
    group.bench_function("bfs/repeated", |b| {
        b.iter(|| algorithms::bfs(black_box(&view), VertexId::from_index(0)).unwrap())
    });
}

fn direct<K, G: Direct<K>>(group: &mut Group, name: &str, input: &Input<K>) {
    build_ops(group, name, || vertices::<K, G>(input), |g| edges(g, input));
    let g: G = build(input);
    group.bench_function(format!("lookup/{name}"), |b| {
        b.iter(|| {
            let g = black_box(&g);
            for &v in &input.case.probes {
                black_box(g.node(input.key(v)).value);
            }
        })
    });
    group.bench_function(format!("neighbors/{name}"), |b| {
        b.iter(|| {
            let g = black_box(&g);
            for &v in &input.case.probes {
                let _ = black_box(g.node(input.key(v)).edges.iter());
            }
        })
    });
    group.bench_function(format!("bfs/{name}"), |b| {
        b.iter(|| bfs(black_box(&g), black_box(&input.keys[0])))
    });
    group.bench_function(format!("dfs/{name}"), |b| {
        b.iter(|| dfs(black_box(&g), black_box(&input.keys[0])))
    });
    group.bench_function(format!("topo/{name}"), |b| {
        b.iter(|| black_box(&g).topological().unwrap())
    });
}

fn run<K: Clone + Ord + Hash>(c: &mut Criterion, name: &str, input: Input<K>) {
    let mut group = c.benchmark_group(format!("identity-{name}"));
    adapter(&mut group, &input);
    direct::<K, Hashed<K>>(&mut group, "hash", &input);
    direct::<K, Tree<K>>(&mut group, "tree", &input);
}
fn study(c: &mut Criterion) {
    let case = common::Case::new("sparse", N);
    let mut group = c.benchmark_group("identity-id");
    build_ops(
        &mut group,
        "indexed",
        || indexed_vertices(N),
        |g| indexed_edges(g, &case),
    );
    reads(&mut group, "indexed", &indexed(&case), &case);
    group.finish();
    run(c, "dense", Input::new(|i| i as u64, Clone::clone));
    run(c, "sparse", Input::new(sparse, Clone::clone));
    run(c, "short", Input::new(short, Clone::clone));
    run(c, "long", Input::new(long, Clone::clone));
    run(c, "arc", Input::new(shared, |s| Arc::from(s.as_ref())));
    run(c, "tuple", Input::new(composite, Clone::clone));
}
fn config() -> Criterion {
    Criterion::default()
        .without_plots()
        .sample_size(12)
        .warm_up_time(Duration::from_millis(25))
        .measurement_time(Duration::from_millis(120))
        .nresamples(5000)
}
criterion_group! {name=benches;config=config();targets=study}
criterion_main!(benches);
