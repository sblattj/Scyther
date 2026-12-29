// The pruned search must pick the same move, with the same value, as a search
// that looks at every position, and must look at far fewer of them.
// Run with: sh tests/run.sh
#define main game_main
#include "../Scyther.cpp"
#undef main
#include <sstream>
#include <string>

int plain_max(int depth);

int plain_min(int depth) {
  if (depth == 0) return eval();
  int min = 9999;
  minimaxMoves[depth].clear();
  getHumanLegalMovesDepth(depth);
  for (size_t i = 0; i < minimaxMoves[depth].size(); i++) {
    applyMove(minimaxMoves[depth][i]);
    int result = plain_max(depth - 1);
    if (result < min) min = result;
    retractMove(minimaxMoves[depth][i]);
  }
  return min;
}

int plain_max(int depth) {
  if (depth == 0) return eval();
  int max = -9999;
  minimaxMoves[depth].clear();
  getComputerLegalMovesDepth(depth);
  for (size_t i = 0; i < minimaxMoves[depth].size(); i++) {
    applyMove(minimaxMoves[depth][i]);
    int result = plain_min(depth - 1);
    if (result > max) max = result;
    retractMove(minimaxMoves[depth][i]);
  }
  return max;
}

unsigned seed;
int pick(int n) {
  seed = seed * 1103515245u + 12345u;
  return (seed >> 16) % n;
}

// a pawn on the last row makes the move generator read off the board
bool pawnOnLastRow() {
  for (int j = 0; j < cols; j++) {
    if (b[0][j] == pawn_val_c || b[rows - 1][j] == pawn_val) return true;
  }
  return false;
}

// With a single legal move the computer has to play it. A game does not get
// here today, because the list of computer moves is never cleared.
bool playsOnlyMove() {
  for (int i = 0; i < rows; i++)
    for (int j = 0; j < cols; j++) b[i][j] = 0;
  b[7][0] = king_val_c;
  b[0][4] = king_val;
  b[1][0] = pawn_val;
  moves.clear(); cmoves.clear();
  moveCount = moveCountComputer = 0;
  win = -2;
  getHumanLegalMoves();
  makeHumanMove(1, 0, 2, 0);
  getComputerLegalMoves();
  if (moveCountComputer != 1) return false;
  selectComputerMove();
  return b[7][0] == 0 && b[7][1] == king_val_c && b[0][4] == king_val;
}

int main() {
  streambuf* screen = cout.rdbuf();
  ostringstream quiet;
  long plainTotal = 0, prunedTotal = 0;
  int positions = 0, failures = 0;

  for (unsigned game = 1; game <= 6; game++) {
    seed = game;
    cout.rdbuf(quiet.rdbuf());
    setup();
    moves.clear(); cmoves.clear();
    moveCount = moveCountComputer = captureHumanCount = movesLooked = 0;
    win = -2;

    for (int turn = 0; turn < 8 && win == -2; turn++) {
      getHumanLegalMoves();
      if (moveCount == 0) break;
      mData human = moves[pick(moveCount)];
      makeHumanMove(human.sx, human.sy, human.ex, human.ey);
      if (win != -2 || pawnOnLastRow()) break;
      getComputerLegalMoves();

      minimaxMoves[maxdepth + 1].clear();
      getComputerLegalMovesDepth(maxdepth + 1);
      vector<mData> root = minimaxMoves[maxdepth + 1];
      if (root.empty()) break;

      int best = -9999;
      size_t bestMove = 0;
      for (size_t i = 0; i < root.size(); i++) {
        applyMove(root[i]);
        int before = movesLooked;
        int plain = plain_min(maxdepth);
        int seen = movesLooked - before;
        int pruned = minimax_min(maxdepth, -9999, 9999);
        movesLooked = before + seen;  // count the plain search only
        if (plain != pruned) failures++;
        if (plain > best) { best = plain; bestMove = i; }
        retractMove(root[i]);
      }
      plainTotal += movesLooked;
      movesLooked = 0;

      int expected[rows][cols];
      applyMove(root[bestMove]);
      for (int i = 0; i < rows; i++)
        for (int j = 0; j < cols; j++) expected[i][j] = b[i][j];
      retractMove(root[bestMove]);

      quiet.str("");
      selectComputerMove();
      for (int i = 0; i < rows; i++)
        for (int j = 0; j < cols; j++)
          if (expected[i][j] != b[i][j]) failures++;
      size_t at = quiet.str().find("Moves Considered: ");
      if (at == string::npos) failures++;
      else prunedTotal += stol(quiet.str().substr(at + 18));
      positions++;
    }
    cout.rdbuf(screen);
  }

  cout.rdbuf(quiet.rdbuf());
  bool onlyMove = playsOnlyMove();
  cout.rdbuf(screen);
  if (!onlyMove) {
    cout << "FAIL: the only legal move was not played\n";
    return 1;
  }

  cout << "positions compared: " << positions
       << "\nevery-position search looked at: " << plainTotal
       << "\npruned search looked at: " << prunedTotal
       << "\ndifferences: " << failures << "\n";
  if (positions < 20 || failures != 0 || prunedTotal * 5 > plainTotal) {
    cout << "FAIL\n";
    return 1;
  }
  cout << "OK\n";
  return 0;
}
