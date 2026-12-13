mod common;
use common::*;
use criterion::{
    BatchSize, BenchmarkGroup, Criterion, criterion_group, criterion_main, measurement::WallTime,
};
use graph::{algorithms::*, schedule::critical_path, *};
use std::{hint::black_box, time::Duration};
type Group<'a> = BenchmarkGroup<'a, WallTime>;
fn reads<const V: usize, G: Vertices + Outgoing + Data<Value = Value<V>>>(
    b: &mut Group,
    name: &str,
    g: &G,
    c: &Case,
) {
    let first = VertexId::from_index(0);
    b.bench_function(format!("random/{name}"), |b| {
        b.iter(|| {
            for &u in &c.probes {
                let _ = black_box(black_box(g).outgoing(u).unwrap());
            }
        })
    });
    b.bench_function(format!("scan/{name}"), |b| {
        b.iter(|| {
            let mut sum = 0usize;
            for u in g.vertices() {
                for (v, _) in g.outgoing(u).unwrap() {
                    sum = sum.wrapping_add(v.index())
                }
            }
            black_box(sum)
        })
    });
    b.bench_function(format!("bfs/{name}"), |b| {
        b.iter(|| bfs(black_box(g), first).unwrap())
    });
    b.bench_function(format!("dfs/{name}"), |b| {
        b.iter(|| dfs(black_box(g), first).unwrap())
    });
    b.bench_function(format!("topo/{name}"), |b| {
        b.iter(|| topological(black_box(g)).unwrap())
    });
    b.bench_function(format!("critical/{name}"), |b| {
        b.iter(|| critical_path(black_box(g), |v| v.0).unwrap())
    });
}
fn mutable<
    const V: usize,
    const E: usize,
    G: Default + Vertices + Grow<Value = Value<V>, Edge = [u8; E]>,
>(
    b: &mut Group,
    name: &str,
    c: &Case,
) {
    b.bench_function(format!("build/{name}"), |b| {
        b.iter_batched(
            || (),
            |()| black_box(c).build::<V, E, G>(),
            BatchSize::PerIteration,
        )
    });
    b.bench_function(format!("add/{name}"), |b| {
        b.iter_batched_ref(
            || c.vertices::<V, E, G>(),
            |g| c.connect(black_box(g)),
            BatchSize::PerIteration,
        )
    });
    reads(b, name, &c.build::<V, E, G>(), c);
}
fn run<const V: usize, const E: usize>(bench: &mut Criterion, c: &Case) {
    let mut b = bench.benchmark_group(format!("{}-v{}-e{E}", c.name, V + 8));
    mutable::<V, E, Embedded<_, _>>(&mut b, "embedded", c);
    mutable::<V, E, Separate<_, _>>(&mut b, "separate", c);
    let build = || Csr::from(black_box(c).build::<V, E, Separate<_, _>>());
    b.bench_function("build/csr", |b| {
        b.iter_batched(|| (), |()| build(), BatchSize::PerIteration)
    });
    reads(&mut b, "csr", &build(), c);
    b.finish();
}
fn layouts(b: &mut Criterion) {
    for n in [512, 8192] {
        for shape in ["chain", "tree", "sparse", "dense", "skew"] {
            let c = Case::new(shape, n);
            run::<0, 0>(b, &c);
            if shape == "sparse" || std::env::var_os("FULL_MATRIX").is_some() {
                run::<248, 0>(b, &c);
                run::<0, 32>(b, &c);
                run::<248, 32>(b, &c);
            }
        }
    }
}
fn config() -> Criterion {
    let c = Criterion::default().without_plots();
    if std::env::var_os("LONG_BENCH").is_some() {
        c
    } else {
        c.sample_size(10)
            .warm_up_time(Duration::from_millis(15))
            .measurement_time(Duration::from_millis(60))
            .nresamples(2000)
    }
}
criterion_group! {name=benches;config=config();targets=layouts}
criterion_main!(benches);
