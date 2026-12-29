#!/bin/sh
# Builds the game and runs the checks. Uses $CXX, or c++.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "${tmp:?}"' EXIT
# stop on any index outside an array, so a move off the board cannot pass by luck
"${CXX:-c++}" -O2 -fsanitize=bounds -fno-sanitize-recover=all -o "$tmp/search_test" tests/search_test.cpp
"${CXX:-c++}" -O2 -o "$tmp/scyther" Scyther.cpp
"${CXX:-c++}" -O2 -o "$tmp/probe" tests/probe.cpp
"$tmp/search_test"

# Whole games from chosen positions have to end with the right message.
sed -e 's/^void setup() {$/void test_setup(); void setup() {/' \
  -e 's/^\( *\)setup();$/\1test_setup();/' Scyther.cpp >"$tmp/game.cpp"
"${CXX:-c++}" -O2 -I "$tmp" -o "$tmp/game_end" tests/game_end.cpp
# ends "what happens" "who moves first and the moves typed" "last message" rows 8..1
ends() {
  export SCYTHER_BOARD="$4$5$6$7$8$9${10}${11}"
  (
    ulimit -t 20
    ulimit -f 2000
    printf "$2" | "$tmp/game_end" >"$tmp/out"
  ) || true
  said=$(grep -E '^YOU (WIN|LOSE)$' "$tmp/out" | head -n 5 | tr '\n' ' ')
  if [ "$said" != "$3 " ]; then
    echo "FAIL: $1: wanted '$3', got '$said'"
    failed=1
  fi
}
failed=0
ends "the computer leaves you no move" '0\n' 'YOU LOSE' \
  -----K ------ ------ ------ ------ ------ --P--- k-----
ends "the computer has no move" '0\n' 'YOU WIN' \
  -----K ------ ------ ------ ------ ------ ------ k-----
ends "you move first and are left no move" '1\nb1a1\n' 'YOU LOSE' \
  -K---- ------ ------ R----- ------ ------ ------ -k----
ends "you move first and the computer has no move" '1\nc1b1\n' 'YOU WIN' \
  -----K ------ ------ ------ ------ ------ ------ --k---
[ "$failed" = 0 ] || exit 1
echo "OK: game end"

# The probe still gives the recorded answers.
"$tmp/probe" <tests/probe_cases.txt >"$tmp/probe.out" || echo "probe crashed" >>"$tmp/probe.out"
if ! cmp -s "$tmp/probe.out" tests/probe_expected.txt; then
  echo "FAIL: the probe answers changed"
  exit 1
fi
echo "OK: probe"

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
