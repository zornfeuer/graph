//! Fixed batches for scripts/profile.py --dynamic.
#[path = "../benches/dynamic/model.rs"]
pub mod model;
use model::*;
use std::{
    hint::black_box,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [layout, op, _, iterations] = args.as_slice() else {
        panic!("layout op 0 iterations")
    };
    let iterations: usize = iterations.parse().unwrap();
    let mode = match layout.as_str() {
        "generation" => Mode::Generation,
        "cross" => Mode::Cross,
        "hash" => Mode::Hash,
        _ => panic!("layout"),
    };
    let mut g = fixture(mode, 2048);
    let mut batch = |count| {
        for _ in 0..count {
            match op.as_str() {
                "bfs" => {
                    black_box(g.walk(false));
                }
                "topo" => {
                    black_box(g.topo().unwrap());
                }
                "churn" => churn(black_box(&mut g), 2048, 8),
                _ => panic!("operation"),
            }
        }
    };
    batch(2048);
    std::thread::sleep(Duration::from_millis(500));
    let unix_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let start = Instant::now();
    batch(iterations);
    let elapsed_ns = start.elapsed().as_nanos();
    std::thread::sleep(Duration::from_millis(300));
    let checksum = g.snapshot().into_iter().fold(0usize, |s, (k, row)| {
        row.into_iter()
            .fold(s.wrapping_mul(31).wrapping_add(k), |a, v| {
                a.wrapping_mul(31).wrapping_add(v)
            })
    });
    println!(
        "{}",
        serde_json::json!({"pid":std::process::id(),"operation":op,"payload":0,"iterations":iterations,"vertices":2048,"edges":g.scan(),"checksum":checksum,"start_unix_ns":unix_ns,"elapsed_ns":elapsed_ns,"ns_per_iteration":elapsed_ns as f64/iterations as f64})
    );
}
