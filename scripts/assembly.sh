#!/bin/sh
# Extract only the four non-inlined comparison functions on macOS.
set -eu
otool -tvV "$1" | awk '
/^[^[:space:]]+:$/ && !/^L/ { print_it = /comparison.*(direct|generic)_(scan|probe)/ }
print_it { print }'
