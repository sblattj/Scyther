// Prints what the game's rules and search say about a position, so another
// implementation can be checked against this one.
//
//   c++ -O2 -o probe tests/probe.cpp && ./probe < tests/probe_cases.txt
//
// Input, repeated until the end: "computer" or "human" (who is to move), a
// search depth in half-moves (1 to 19), then 8 rows of 6 squares, row 8 first,
// as the game draws the board: KRBNP are the computer's, krbnp the human's,
// - is empty.
//
// Output per position:
//   moves: every legal move, in the game's order (row 1 to 8, column A to F,
//          then by direction). The first of equally good moves is picked.
//   value: the score of the position, higher is better for the computer:
//          material (king 6000, bishop, rook, knight 20, pawn 5; computer
//          minus human) plus the number of moves the computer has in the
//          position given. 9000 + d: the human king is taken, -9000 - d: the
//          computer's (d = half-moves left, counting the capture, so sooner
//          counts for more).
//          9999: the human has no move, -9999: the computer has none (not at
//          the last half-move, which gets the ordinary score).
//   move:  the move picked, or "none" when there is no legal move
#define main game_main
#include "../Scyther.cpp"
#undef main
#include <string>

string name(const mData& m) {
  string s;
  s += char('A' + m.sy);
  s += char('1' + m.sx);
  s += char('A' + m.ey);
  s += char('1' + m.ex);
  return s;
}

bool readBoard() {
  const string pieces = "KBRNPkbrnp";
  for (int i = rows - 1; i >= 0; i--) {
    for (int j = 0; j < cols; j++) {
      char c;
      if (!(cin >> c)) return false;
      size_t at = pieces.find(c);
      if (c == '-') b[i][j] = 0;
      else if (at == string::npos) return false;
      else b[i][j] = at < 5 ? int(at) + 1 : -(int(at) - 4);
    }
  }
  return true;
}

int main() {
  string side;
  int ply;
  while (cin >> side) {
    if ((side != "computer" && side != "human") || !(cin >> ply) ||
        ply < 1 || ply > 19 || !readBoard()) {
      cerr << "bad position\n";
      return 1;
    }
    bool computer = side == "computer";

    // the score counts the computer's moves in the position being searched from
    minimaxMoves[1].clear();
    getComputerLegalMovesDepth(1);
    moveCountComputer = minimaxMoves[1].size();

    minimaxMoves[ply].clear();
    if (computer) getComputerLegalMovesDepth(ply);
    else getHumanLegalMovesDepth(ply);
    vector<mData> legal = minimaxMoves[ply];

    cout << "moves:";
    for (size_t i = 0; i < legal.size(); i++) cout << " " << name(legal[i]);
    cout << "\n";
    if (legal.empty()) {
      cout << "value: none\nmove: none\n";
      continue;
    }

    int value = 0;
    int best = -1;
    if (computer) {
      best = findBestMove(ply, value);
    }
    else {
      value = 10000;
      for (size_t i = 0; i < legal.size(); i++) {
        applyMove(legal[i]);
        int result = legal[i].cpid == king_val_c
          ? -kingTaken - ply
          : minimax_max(ply - 1, -10000, value);
        retractMove(legal[i]);
        if (result < value) {
          value = result;
          best = i;
        }
      }
    }
    cout << "value: " << value << "\nmove: " << name(legal[best]) << "\n";
  }
  return 0;
}
