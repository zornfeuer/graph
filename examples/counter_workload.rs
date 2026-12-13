//! A fixed amount of work for Instruments. Run via scripts/profile.py.
#![forbid(unsafe_code)]
#[path = "../benches/common/mod.rs"]
pub mod common;

use common::Case;
use graph::{Data, Embedded, Grow, Outgoing, Separate, Vertices, algorithms::topological};
use std::{
    hint::black_box,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

fn mixed<const P: usize>(graph: &(impl Vertices + Outgoing + Data<Value = [u8; P]>)) -> usize {
    let mut sum = 0usize;
    for u in graph.vertices() {
        sum = sum.wrapping_add(graph.get(u).unwrap()[0] as usize);
        for (v, _) in graph.outgoing(u).unwrap() {
            sum = sum.wrapping_add(v.index());
        }
    }
    sum
}

#[inline(never)]
fn batch<T>(iterations: usize, mut work: impl FnMut() -> T) {
    for _ in 0..iterations {
        black_box(work());
    }
}

fn measure<const P: usize, G>(operation: &str, iterations: usize)
where
    G: Default + Vertices + Grow<Value = [u8; P], Edge = [u8; 0]>,
{
    let input = Case::new("sparse", 8192);
    let mut graph = G::default();
    for i in 0..input.n {
        graph.add_vertex([(i % 7 + 1) as u8; P]);
    }
    input.connect(&mut graph);
    let edges = input.edges.len();
    black_box((&input.name, &input.probes));
    drop(input);
    let order = topological(&graph).unwrap();
    assert_eq!(order.len(), graph.len());
    let checksum = if operation == "topo" {
        order
            .iter()
            .fold(0usize, |s, v| s.wrapping_mul(31).wrapping_add(v.index()))
    } else {
        mixed(&graph)
    };
    drop(order);
    let run = |count| match operation {
        "topo" => batch(count, || topological(black_box(&graph)).unwrap()),
        "mixed" => batch(count, || mixed(black_box(&graph))),
        _ => unreachable!(),
    };
    run(2048);
    // Idle gaps delimit the measured loop from setup and teardown on the timeline.
    std::thread::sleep(Duration::from_millis(500));
    let unix_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let start = Instant::now();
    run(iterations);
    let elapsed_ns = start.elapsed().as_nanos();
    std::thread::sleep(Duration::from_millis(300));
    println!(
        "{}",
        serde_json::json!({
            "pid":std::process::id(),"operation":operation,"payload":P,
            "iterations":iterations,"vertices":graph.len(),"edges":edges,"seed":42,
            "checksum":checksum,"start_unix_ns":unix_ns,"elapsed_ns":elapsed_ns,
            "ns_per_iteration":elapsed_ns as f64/iterations as f64
        })
    );
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [layout, op, bytes, count] = args.as_slice() else {
        panic!("layout operation bytes iterations")
    };
    let count: usize = count.parse().unwrap();
    assert!(count > 0 && matches!(op.as_str(), "topo" | "mixed"));
    match (layout.as_str(), bytes.as_str()) {
        ("embedded", "8") => measure::<8, Embedded<_, _>>(op, count),
        ("separate", "8") => measure::<8, Separate<_, _>>(op, count),
        ("embedded", "256") => measure::<256, Embedded<_, _>>(op, count),
        ("separate", "256") => measure::<256, Separate<_, _>>(op, count),
        _ => panic!("unsupported layout or payload"),
    }
}
