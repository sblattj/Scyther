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

   The computer only thinks about four moves deep, have fun and try to win! 
    
   If you want more of a challenge, remove showing where captures are.
```
