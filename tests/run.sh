#!/bin/sh
# Builds the game and runs the checks. Uses $CXX, or c++.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "${tmp:?}"' EXIT
"${CXX:-c++}" -O2 -o "$tmp/search_test" tests/search_test.cpp
"${CXX:-c++}" -O2 -o "$tmp/scyther" Scyther.cpp
"$tmp/search_test"

# When input ends the game has to stop, and stop cleanly. The limits on CPU
# seconds and file size end a game that loops.
play() {
  (
    ulimit -t 20
    ulimit -f 2000
    printf "$1" | "$tmp/scyther" >"$tmp/out"
  )
}
for input in '0\n' '1\n' '1\nc3c4'; do
  if ! play "$input"; then
    echo "FAIL: the game did not stop cleanly at end of input"
    exit 1
  fi
done

# The last input above is a move with no newline after it. It is still played.
if ! grep -q 'Computer Makes Move' "$tmp/out"; then
  echo "FAIL: the last move was dropped"
  exit 1
fi
echo "OK: end of input"
