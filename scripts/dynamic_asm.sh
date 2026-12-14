#!/bin/sh
set -eu
otool -tvV "$1" | awk '
/^[^[:space:]]+:$/ && !/^L/ {
    selected = /7dynamic5model.*5Graph(6delete|6unlink|4walk):$/
}
selected {print}'
