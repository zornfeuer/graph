#!/bin/sh
set -eu
filter='study-8192-((8|256)-natural/topo/(embedded|separate)|256-natural/mixed/(embedded|separate)|256-codegen/.*)'
for run in repeat1 repeat2; do
  CRITERION_HOME="target/$run" LONG_BENCH=1 cargo bench --bench study -- "$filter"
done
