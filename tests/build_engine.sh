#!/bin/sh
# Builds tests/engine.cpp, the C++ search with a clock: sh tests/build_engine.sh OUTPUT
set -eu
cd "$(dirname "$0")/.."
out=${1:?usage: build_engine.sh OUTPUT (a full path)}
tmp=$(mktemp -d)
trap 'rm -rf "${tmp:?}"' EXIT
awk '{ print } /^void applyMove\(mData md\) \{$/ { print "  tick();"; n++ } END { exit n != 1 }' \
  Scyther.cpp >"$tmp/timed.cpp"
"${CXX:-c++}" -O3 -I "$tmp" -o "$out" tests/engine.cpp
