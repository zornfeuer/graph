#[path = "../benches/dynamic/model.rs"]
pub mod model;
use model::*;
use std::hint::black_box;

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;
fn meter<T>(name: &str, op: &str, f: impl FnOnce() -> T) {
    let profiler = dhat::Profiler::builder().testing().build();
    let value = black_box(f());
    let s = dhat::HeapStats::get();
    drop(value);
    drop(profiler);
    println!(
        "{name},{op},{},{},{},{},{}",
        s.total_blocks, s.total_bytes, s.curr_blocks, s.curr_bytes, s.max_bytes
    );
}
fn main() {
    println!("mode,operation,total_blocks,total_bytes,live_blocks,live_bytes,peak_bytes");
    for mode in MODES {
        let name = format!("{mode:?}");
        meter(&name, "graph", || fixture(mode, 2048));
        let g = fixture(mode, 2048);
        meter(&name, "bfs", || g.walk(false));
        meter(&name, "topo", || g.topo());
        meter(&name, "age10", || {
            let mut x = fixture(mode, 128);
            churn(&mut x, 128, 1280);
            x
        });
    }
    for p in [100, 90, 75, 50, 25, 10] {
        let name = format!("random{p}");
        let make = || fragmented(2304, 230400 / p, "random");
        meter(&name, "graph", make);
        let x = make();
        meter(&name, "bfs", || x.walk(false));
        meter(&name, "topo", || x.topo());
        if p == 10 {
            meter(&name, "compact", || x.rebuild(&Default::default()));
            meter(&name, "freeze", || x.freeze());
        }
    }
}
