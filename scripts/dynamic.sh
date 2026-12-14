#!/bin/sh
set -eu
CRITERION_HOME=target/dynamic cargo bench --locked --bench dynamic
filter='dynamic-((Hash|Shift|Swap|Generation|Reverse|Cross)/(leaf|mix0|mix16|bfs)|random10/(bfs|dense|csr|freeze|compact|keep128|snapshot128|pack128))$'
for run in dynamic-a dynamic-b; do
    CRITERION_HOME="target/$run" cargo bench --locked --bench dynamic -- "$filter" \
      --warm-up-time 0.1 --measurement-time 0.35 --sample-size 20
done
cargo run --locked --release --example dynamic_memory >results/dynamic/memory.csv
python3 scripts/dynamic_results.py
