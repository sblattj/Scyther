# Morphe Engine

Morphe is a modified version of chess.

Morphe Engine was built in C++.

# Play Morphe

```
./Scyther.bin
```

Build it from source on Mac or Linux:

```
c++ -O2 -o scyther Scyther.cpp
./scyther
```

Run the checks:

```
sh tests/run.sh
```

The game stops when its input ends.

`tests/probe.cpp` prints the legal moves, the score and the chosen move for any
position, to check another implementation against this one. The input format is
at the top of the file.

    c++ -O2 -o /tmp/probe tests/probe.cpp && /tmp/probe < tests/probe_cases.txt
# The Rust version

`rust/` holds the same game with a new engine. It needs [Rust](https://rustup.rs)
1.87 or later and nothing else.

```
cd rust
cargo run --release         # thinks for 1 second a move
cargo run --release -- 5    # 5 seconds a move
```

The screen and the commands are those of the C++ game: type a move as `c3c4`.

- `rust/RULES.md`: the rules, as the C++ code plays them.
- `rust/src/board.rs`: the board and the move finder. Each set of pieces is one
  64-bit number, and one table gives the moves of every piece for both sides.
- `rust/src/search.rs`: the search. It looks one half-move deeper each round until
  the time is up, remembers positions it has seen, and tries the best moves first.
- `rust/src/game.rs`: the text game.

Run the checks:

```
cd rust && cargo test --release
```

They hold the Rust version to the C++ one and to plain minimax:

- the same legal moves in the same order, and the same number of lines of play 3 to
  6 half-moves deep, in 3169 positions written by `tests/freeze.cpp`;
- the same screen, byte for byte, in recorded games with good and bad input;
- the same value as plain minimax, which looks at every line and remembers nothing,
  1 to 5 half-moves deep. Where a line ends in the middle of captures, both play
  the captures out with the same code; that part is checked on its own, to the end
  in 1720 of the 3169 positions and three half-moves deep in the rest;
- a search cut short by the clock still gives a best move of the last round it
  finished, or a better one, and leaves nothing wrong behind.

# More Details

```
The initial position is:

  8   - K - - - -  (COMPUTER)
  7   N B R R B N
  6   - - P P - -
  5   - - - - - -
  4   - - - - - -
  3   - - p p - -
  2   n b r r b n
  1   - - - - k -  (HUMAN)
      A B C D E F

   K,R,B,N,P are the computer's King, Rooks, Bishops, Knights, and Pawns
      (moving DOWN the board).

   k,r,b,n,p are the human's King, Rooks, Bishops, Knights, and Pawns
      (moving UP the board).

   Each time a player moves, their piece "morphes" into a different piece.

   The ordering of this morphe is Knight -> Rook -> Bishop -> Knight -> Rook -> Bishop ... etc

   The computer in the C++ version only looks five half-moves ahead, have fun and try to win!
    
   If you want more of a challenge, remove showing where captures are.
```
