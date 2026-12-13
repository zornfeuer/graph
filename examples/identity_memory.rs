//! Heap demand of graphs and (separately) one traversal of a prebuilt graph.
#[path = "../benches/identity/model.rs"]
pub mod model;
use graph::{VertexId, algorithms};
use model::*;
use std::{hash::Hash, hint::black_box, sync::Arc};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn meter<T>(key: &str, layout: &str, operation: &str, run: impl FnOnce() -> T) {
    let profiler = dhat::Profiler::builder().testing().build();
    let result = black_box(run());
    let stats = dhat::HeapStats::get();
    drop(result);
    drop(profiler);
    println!(
        "{key},{layout},{operation},{},{},{},{},{}",
        stats.total_blocks, stats.total_bytes, stats.curr_blocks, stats.curr_bytes, stats.max_bytes
    );
}

fn direct<K, G: Direct<K>>(key: &str, layout: &str, input: &Input<K>) {
    meter(key, layout, "graph", || build::<K, G>(input));
    let g: G = build(input);
    meter(key, layout, "bfs", || bfs(&g, &input.keys[0]));
    meter(key, layout, "dfs", || dfs(&g, &input.keys[0]));
    meter(key, layout, "topo", || g.topological().unwrap());
}

fn run<K: Clone + Ord + Hash>(key: &str, input: Input<K>) {
    meter(key, "keyed", "graph", || keyed(&input));
    meter(key, "repeated", "names", || {
        input.keys.iter().map(input.own).collect::<Vec<_>>()
    });
    let g = keyed(&input);
    meter(key, "keyed", "bfs", || {
        algorithms::bfs(g.graph(), g.resolve(&input.keys[0]).unwrap()).unwrap()
    });
    meter(key, "keyed", "dfs", || {
        algorithms::dfs(g.graph(), g.resolve(&input.keys[0]).unwrap()).unwrap()
    });
    meter(key, "keyed", "topo", || {
        algorithms::topological(g.graph()).unwrap()
    });
    direct::<K, Hashed<K>>(key, "hash", &input);
    direct::<K, Tree<K>>(key, "tree", &input);
}

fn main() {
    println!("key,layout,operation,total_blocks,total_bytes,live_blocks,live_bytes,peak_bytes");
    let case = common::Case::new("sparse", N);
    meter("id", "indexed", "graph", || indexed(&case));
    let g = indexed(&case);
    let start = VertexId::from_index(0);
    meter("id", "indexed", "bfs", || {
        algorithms::bfs(&g, start).unwrap()
    });
    meter("id", "indexed", "dfs", || {
        algorithms::dfs(&g, start).unwrap()
    });
    meter("id", "indexed", "topo", || {
        algorithms::topological(&g).unwrap()
    });
    run("dense", Input::new(|i| i as u64, Clone::clone));
    run("sparse", Input::new(sparse, Clone::clone));
    run("short", Input::new(short, Clone::clone));
    run("long", Input::new(long, Clone::clone));
    run("arc", Input::new(shared, |s| Arc::from(s.as_ref())));
    run("tuple", Input::new(composite, Clone::clone));
}
