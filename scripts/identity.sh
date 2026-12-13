#!/bin/sh
set -eu
CRITERION_HOME=target/identity cargo bench --locked --bench identity
filter='identity-(id/bfs/indexed|long/bfs/(resolved|keyed|repeated|hash|tree)|(long|arc)/edges/hash|dense/(lookup|bfs)/(hash|tree|keyed))$'
for run in identity-a identity-b; do
    CRITERION_HOME="target/$run" cargo bench --locked --bench identity -- "$filter" \
      --warm-up-time 0.3 --measurement-time 1 --sample-size 24
done
