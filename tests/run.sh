#!/bin/sh
# Builds the game and runs the checks. Uses $CXX, or c++.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "${tmp:?}"' EXIT
"${CXX:-c++}" -O2 -o "$tmp/search_test" tests/search_test.cpp
"${CXX:-c++}" -O2 -o "$tmp/scyther" Scyther.cpp
"$tmp/search_test"

# When input ends the game has to stop. head cuts off a game that loops.
for first in 0 1; do
  lines=$(printf '%s\n' "$first" | "$tmp/scyther" | head -n 500 | wc -l)
  if [ "$lines" -ge 500 ]; then
    echo "FAIL: the game did not stop at end of input"
    exit 1
  fi
done

# A last move with no newline after it is still played.
if ! printf '1\nc3c4' | "$tmp/scyther" | head -n 500 | grep -q 'Computer Makes Move'; then
  echo "FAIL: the last move was dropped"
  exit 1
fi
echo "OK: end of input"
