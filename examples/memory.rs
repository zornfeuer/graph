#[path = "../benches/common/mod.rs"]
mod common;
use common::Case;
use graph::*;
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn measure<G>(label: &str, build: impl FnOnce() -> G) {
    let profiler = dhat::Profiler::builder().testing().build();
    let graph = std::hint::black_box(build());
    let s = dhat::HeapStats::get();
    drop(graph);
    drop(profiler);
    println!(
        "{label},{},{},{},{},{}",
        s.total_blocks, s.total_bytes, s.curr_blocks, s.curr_bytes, s.max_bytes
    );
}
fn main() {
    let n = std::env::args()
        .nth(1)
        .map(|v| v.parse().expect("vertex count"))
        .unwrap_or(8192);
    let c = Case::new("sparse", n);
    std::hint::black_box((&c.name, &c.probes));
    println!("layout,total_blocks,total_bytes,live_blocks,live_bytes,peak_bytes");
    measure("embedded", || c.build::<248, 0, Embedded<_, _>>());
    measure("separate", || c.build::<248, 0, Separate<_, _>>());
    measure("csr", || Csr::from(c.build::<248, 0, Separate<_, _>>()));
    measure("csr_embedded", || {
        Csr::from(c.build::<248, 0, Embedded<_, _>>())
    });
    // Build before starting dhat to isolate scratch space and returned vectors.
    let graph = Csr::from(c.build::<248, 0, Separate<_, _>>());
    measure("topo_only", || algorithms::topological(&graph).unwrap());
    measure("plan_only", || {
        schedule::critical_path(&graph, |v| v.0).unwrap()
    });
}
