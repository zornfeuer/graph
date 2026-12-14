mod controls;
pub mod model;
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use graph::algorithms::bfs;
use model::*;
use std::{collections::HashSet, hint::black_box, time::Duration};

fn study(c: &mut Criterion) {
    let n = 2048;
    for mode in MODES {
        let g = fixture(mode, n);
        let name = format!("{mode:?}");
        let mut group = c.benchmark_group(format!("dynamic-{name}"));
        group.bench_function("build", |b| b.iter(|| fixture(mode, black_box(n))));
        for (op, key) in [("root", 0), ("leaf", n / 2), ("last", n - 1)] {
            group.bench_function(op, |b| {
                b.iter_batched_ref(
                    || g.clone(),
                    |x| x.delete(black_box(key)),
                    BatchSize::PerIteration,
                )
            });
        }
        for (op, dfs) in [("bfs", false), ("dfs", true)] {
            group.bench_function(op, |b| b.iter(|| black_box(&g).walk(dfs)));
        }
        group.bench_function("topo", |b| b.iter(|| black_box(&g).topo()));
        for reads in [0, 1, 16] {
            group.bench_function(format!("mix{reads}"), |b| {
                b.iter_batched_ref(
                    || g.clone(),
                    |x| {
                        churn(x, n, 8);
                        for _ in 0..reads {
                            black_box(x.walk(false));
                        }
                    },
                    BatchSize::PerIteration,
                )
            });
        }
        if matches!(
            mode,
            Mode::Generation | Mode::Cross | Mode::Reverse | Mode::Holes | Mode::Packed
        ) {
            for rounds in [0, 1, 10, 100] {
                let mut x = fixture(mode, 128);
                churn(&mut x, 128, rounds * 128);
                assert_eq!(x.scan(), 191);
                group.bench_function(format!("age{rounds}"), |b| b.iter(|| black_box(&x).topo()));
            }
        }
    }
    for pct in [100, 90, 75, 50, 25, 10] {
        for pattern in if pct == 50 {
            &["even", "tail", "random"][..]
        } else {
            &["random"][..]
        } {
            let x = fragmented(2304, 230400 / pct, pattern);
            let mut group = c.benchmark_group(format!("dynamic-{pattern}{pct}"));
            group.bench_function("scan", |b| b.iter(|| black_box(&x).scan()));
            group.bench_function("bfs", |b| b.iter(|| black_box(&x).walk(false)));
            group.bench_function("topo", |b| b.iter(|| black_box(&x).topo()));
            if pct == 10 {
                let dense = x.rebuild(&HashSet::new());
                let (csr, keys) = x.freeze();
                group.bench_function("compact", |b| {
                    b.iter_with_large_drop(|| x.rebuild(&HashSet::new()))
                });
                group.bench_function("freeze", |b| b.iter_with_large_drop(|| x.freeze()));
                group.bench_function("dense", |b| b.iter(|| black_box(&dense).walk(false)));
                group.bench_function("csr", |b| b.iter(|| bfs(&csr, keys[&0]).unwrap()));
                for r in [1, 32, 128] {
                    for kind in ["keep", "pack", "snapshot"] {
                        group.bench_function(format!("{kind}{r}"), |b| {
                            b.iter(|| {
                                if kind == "snapshot" {
                                    let (s, k) = x.freeze();
                                    for _ in 0..r {
                                        black_box(bfs(&s, k[&0]).unwrap());
                                    }
                                } else {
                                    let packed;
                                    let view = if kind == "pack" {
                                        packed = x.rebuild(&HashSet::new());
                                        &packed
                                    } else {
                                        &x
                                    };
                                    for _ in 0..r {
                                        black_box(view.walk(false));
                                    }
                                }
                            })
                        });
                    }
                }
            }
        }
    }
    let mut group = c.benchmark_group("dynamic-batch");
    let g = fixture(Mode::Shift, n);
    for k in [1, 16, 128] {
        let keys: HashSet<_> = (n / 2..n / 2 + k).collect();
        group.bench_function(format!("shift{k}"), |b| {
            b.iter_batched_ref(
                || g.clone(),
                |x| {
                    for i in n / 2..n / 2 + k {
                        x.delete(i)
                    }
                },
                BatchSize::PerIteration,
            )
        });
        group.bench_function(format!("rebuild{k}"), |b| {
            b.iter_with_large_drop(|| g.rebuild(&keys))
        });
    }
}
criterion_group! {name=benches;config=Criterion::default().without_plots().sample_size(12).warm_up_time(Duration::from_millis(20)).measurement_time(Duration::from_millis(65)).nresamples(4000);targets=study,controls::controls}
criterion_main!(benches);
