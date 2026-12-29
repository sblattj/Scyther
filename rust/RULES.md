# The rules, as Scyther.cpp plays them

The board has 6 columns (A to F) and 8 rows. The human (small letters) starts on
rows 1 to 3 and plays up the board. The computer (capitals) starts on rows 6 to 8
and plays down. Whoever starts the program picks who moves first.

"Forward" is up for the human and down for the computer.

| Piece  | Moves to an empty square                    | Captures                          | Becomes |
|--------|---------------------------------------------|-----------------------------------|---------|
| King   | one step sideways: human left, computer right | one step left or right          | King    |
| Knight | the four chess knight jumps that go forward | any of the eight knight jumps     | Rook    |
| Rook   | any distance forward, left or right         | any distance, backward too        | Bishop  |
| Bishop | any distance along the two forward diagonals | any distance, backward too       | Knight  |
| Pawn   | one step forward                            | one step diagonally forward       | Pawn    |

- A knight, rook or bishop changes into the next piece after every move it makes,
  captures included. Nothing changes when it stays put.
- Rooks and bishops cannot pass over a piece. Knights can.
- A pawn has no double step and no promotion. On the last row it is stuck.
- There is no check. A king may be left where it can be taken, and may step there.
- Taking the king wins at once.
- A player with no legal move on their turn loses at once.
- There are no draws. Without captures no position can come back: kings step one
  way only, everything else goes forward, except a rook going sideways, which
  turns into a bishop that must go forward. Captures run out. So every game ends.
- Turning the board half way round and swapping the sides gives the same game.

Legal moves are listed by starting square, A1 to F1, then A2 to F2 and so on.
From one square they go by direction, nearest square first:

- King: right, left.
- Knight: (rows up, columns right) 2,1; 1,2; 1,-2; 2,-1; -1,2; -2,1; -2,-1; -1,-2.
- Rook: up, right, down, left.
- Bishop: up-right, up-left, down-right, down-left.
- Pawn: straight on, right capture, left capture.

The C++ search takes the first of equally good moves, so the order matters there.
