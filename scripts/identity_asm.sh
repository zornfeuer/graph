#!/bin/sh
# macOS: pass the path printed by cargo bench --bench identity --no-run.
set -eu
otool -tvV "$1" | awk '
/^[^[:space:]]+:$/ && !/^L/ {
    selected = /identity5model3bfs.*string6String.*(HashMap|BTreeMap)/ || /identity5model11keyed_edges.*string6String/
}
selected { print }'
