#[path = "../common/mod.rs"]
mod common;
mod comparison;
mod locality;
use criterion::{Criterion, criterion_group, criterion_main};
use graph::{Data, Grow, Invalid, Outgoing, VertexId, Vertices};
use std::time::Duration;

fn config() -> Criterion {
    let c = Criterion::default().without_plots();
    if std::env::var_os("LONG_BENCH").is_some() {
        c.sample_size(40)
            .warm_up_time(Duration::from_secs(1))
            .measurement_time(Duration::from_secs(3))
    } else {
        c.sample_size(12)
            .warm_up_time(Duration::from_millis(25))
            .measurement_time(Duration::from_millis(100))
            .nresamples(5000)
    }
}
criterion_group! {name=study;config=config();targets=locality::study,comparison::study}
criterion_main!(study);
