# Morphe Engine

Morphe is a modified version of chess.

There are two versions here, with the same rules, screen and commands:

- **C++**: the original, in `Scyther.cpp`. It looks five half-moves ahead.
- **Rust**: a newer and stronger engine, in `rust/`. It thinks for a set time a move.

In both you type a move as `c3c4`.

# Play the Rust version

It needs [Rust](https://rustup.rs) 1.87 or later and nothing else.

```
cd rust
cargo run --release         # thinks for 1 second a move
cargo run --release -- 5    # 5 seconds a move
```

# Play the C++ version

Build it from source on Mac or Linux:

```
c++ -O2 -o scyther Scyther.cpp
./scyther
```

`./Scyther.bin` is a ready-made program for Intel Macs. A Mac with an Apple chip
needs Rosetta to run it.

Run the checks:

```
sh tests/run.sh
```

The game stops when its input ends.

`tests/probe.cpp` prints the legal moves, the score and the chosen move for any
position, to check another implementation against this one. The input format is
at the top of the file.

    c++ -O2 -o /tmp/probe tests/probe.cpp && /tmp/probe < tests/probe_cases.txt

# How the Rust version works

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

## Matches against the C++ engine

Both engines got the same time per move. Every opening is 2 to 7 random moves and
was played twice, once from each side. The game has no draws.

| time a move | games | Rust won | Rust lost | Rust looks ahead | C++ looks ahead |
|---|---|---|---|---|---|
| 10 ms | 400 | 363 | 37 | 6.2 | 5.4 |
| 100 ms | 200 | 181 | 19 | 8.0 | 6.4 |
| 1 second | 80 | 74 | 6 | 10.1 | 7.6 |

"Looks ahead" is the average number of half-moves of the last finished round. Rust
also plays captures out past that depth.

- The C++ side is the search of `Scyther.cpp` with a clock around it
  (`tests/engine.cpp`), one half-move deeper each round. The game itself always
  looks 5 half-moves ahead. A round cut short by the clock is thrown away there,
  while Rust can use a better move it already found.
- At 100 ms Rust looked at 5.1 million positions a second and the C++ search made
  15.4 million moves a second. These are not the same unit: a Rust position includes
  finding its moves and playing captures out.
- The matches ran on a computer that was busy with other work, so the depths and
  speeds would be higher on a quiet one. The engines took turns and never thought
  at the same time. The 1 second match was paused 20 times for other work, which
  could only cut short a move of the Rust side.

Play them again:

```
sh tests/build_engine.sh /tmp/cpp_engine
cd rust
cargo run --release --example versus -- /tmp/cpp_engine 100 100 2
```

The numbers are milliseconds a move, openings and the seed of the openings. The
table used `10 200 1`, `100 100 2` and `1000 40 3`.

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
