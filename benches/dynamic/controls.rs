use crate::model::*;
use criterion::{BatchSize, Criterion};
use std::hint::black_box;

pub fn controls(c: &mut Criterion) {
    let n = 2048;
    for mode in [
        Mode::Generation,
        Mode::Reverse,
        Mode::Cross,
        Mode::Hash,
        Mode::Swap,
    ] {
        let mut group = c.benchmark_group(format!("dynamic-{mode:?}"));
        let mut local = Graph::new(mode);
        for k in 0..n {
            local.add(k);
        }
        for k in n / 2..n {
            local.edge(k - n / 2, k);
            local.edge((k + 1) % (n / 2), k)
        }
        for k in 1..n / 2 {
            local.edge(k - 1, k)
        }
        group.bench_function("local", |b| {
            b.iter_batched_ref(
                || local.clone(),
                |x| x.delete(black_box(n / 2)),
                BatchSize::PerIteration,
            )
        });
        let mut empty = Graph::new(mode);
        for k in 0..n {
            empty.add(k);
        }
        group.bench_function("isolated", |b| {
            b.iter_batched_ref(
                || empty.clone(),
                |x| x.delete(black_box(n / 2)),
                BatchSize::PerIteration,
            )
        });
        group.bench_function("insert64", |b| {
            b.iter_batched_ref(
                || empty.clone(),
                |x| {
                    for k in n..n + 64 {
                        black_box(x.add(k));
                    }
                },
                BatchSize::PerIteration,
            )
        });
        group.bench_function("edges64", |b| {
            b.iter_batched_ref(
                || empty.clone(),
                |x| {
                    for k in 0..64 {
                        x.edge(k, n - 1 - k)
                    }
                },
                BatchSize::PerIteration,
            )
        });
    }
    let mut group = c.benchmark_group("dynamic-fixed");
    for p in [100, 90, 75, 50, 25, 10] {
        let x = fragmented(2400 * p / 100, 2400, "random");
        group.bench_function(format!("topo{p}"), |b| b.iter(|| black_box(&x).topo()));
    }
}
