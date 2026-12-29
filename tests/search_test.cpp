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
    int result;
    if (minimaxMoves[depth][i].cpid == king_val_c) { result = -kingTaken - depth; movesLooked++; }
    else result = plain_max(depth - 1);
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
    int result;
    if (minimaxMoves[depth][i].cpid == king_val) { result = kingTaken + depth; movesLooked++; }
    else result = plain_min(depth - 1);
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

void clearGame() {
  for (int i = 0; i < rows; i++)
    for (int j = 0; j < cols; j++) b[i][j] = 0;
  moves.clear(); cmoves.clear();
  moveCount = moveCountComputer = captureHumanCount = movesLooked = 0;
  win = -2;
}

// The search has to consider exactly the moves the game allows, in its order.
bool same(const vector<mData>& real, const vector<mData>& searched) {
  if (real.size() != searched.size()) return false;
  for (size_t i = 0; i < real.size(); i++)
    if (real[i].sx != searched[i].sx || real[i].sy != searched[i].sy ||
        real[i].ex != searched[i].ex || real[i].ey != searched[i].ey) return false;
  return true;
}

bool searchSeesHumanMoves() {
  moves.clear(); moveCount = 0; captureHumanCount = 0;
  getHumanLegalMoves();
  minimaxMoves[1].clear();
  getHumanLegalMovesDepth(1);
  return same(moves, minimaxMoves[1]);
}

bool searchSeesComputerMoves() {
  getComputerLegalMoves();
  minimaxMoves[1].clear();
  getComputerLegalMovesDepth(1);
  return same(cmoves, minimaxMoves[1]);
}

// With a single legal move the computer has to play it.
bool playsOnlyMove() {
  clearGame();
  b[7][0] = king_val_c;
  b[0][4] = king_val;
  b[1][0] = pawn_val;
  getHumanLegalMoves();
  makeHumanMove(1, 0, 2, 0);
  getComputerLegalMoves();
  if (moveCountComputer != 1) return false;
  ostringstream said;
  streambuf* out = cout.rdbuf(said.rdbuf());
  selectComputerMove();
  cout.rdbuf(out);
  if (said.str().find("Computer Makes Move") == string::npos) return false;
  return b[7][0] == 0 && b[7][1] == king_val_c && b[0][4] == king_val;
}

// The list holds this turn's moves only, so "no move left" is seen.
bool listIsFresh() {
  clearGame();
  setup();
  getComputerLegalMoves();
  int first = moveCountComputer;
  getComputerLegalMoves();
  if (moveCountComputer != first || (int)cmoves.size() != first) return false;
  clearGame();
  b[7][5] = king_val_c;  // the king only steps right, and there is no right
  b[0][0] = king_val;
  getComputerLegalMoves();
  if (moveCountComputer != 0) return false;
  selectComputerMove();
  return win == -1;
}

// A computer pawn on the last row has nowhere to go, and must not look there.
bool stopsAtTheEdge() {
  clearGame();
  b[0][2] = pawn_val_c;
  getComputerLegalMoves();
  minimaxMoves[1].clear();
  getComputerLegalMovesDepth(1);
  return cmoves.empty() && minimaxMoves[1].empty();
}

// The human rook attacks the computer's king, so the king has to step aside.
bool keepsItsKing() {
  clearGame();
  b[7][1] = king_val_c;
  b[6][5] = pawn_val_c;
  b[0][1] = rook_val;
  b[0][4] = king_val;
  getComputerLegalMoves();
  selectComputerMove();
  return b[7][2] == king_val_c;
}

// The computer takes the human king when it can.
bool takesTheKing() {
  clearGame();
  b[7][0] = king_val_c;
  b[5][3] = rook_val_c;
  b[0][3] = king_val;
  b[2][0] = rook_val;
  getComputerLegalMoves();
  selectComputerMove();
  return b[0][3] == bishop_val_c || b[0][3] == rook_val_c;
}

int main() {
  streambuf* screen = cout.rdbuf();
  ostringstream quiet;
  long plainTotal = 0, prunedTotal = 0;
  int positions = 0, failures = 0;

  for (unsigned game = 1; game <= 6; game++) {
    seed = game;
    cout.rdbuf(quiet.rdbuf());
    clearGame();
    setup();

    for (int turn = 0; turn < 8 && win == -2; turn++) {
      if (!searchSeesHumanMoves()) failures++;
      if (moveCount == 0) break;
      mData human = moves[pick(moveCount)];
      makeHumanMove(human.sx, human.sy, human.ex, human.ey);
      if (win != -2) break;
      if (!searchSeesComputerMoves()) failures++;

      minimaxMoves[maxdepth + 1].clear();
      getComputerLegalMovesDepth(maxdepth + 1);
      vector<mData> root = minimaxMoves[maxdepth + 1];
      if (root.empty()) break;

      int best = -10000;
      size_t bestMove = 0;
      for (size_t i = 0; i < root.size(); i++) {
        applyMove(root[i]);
        int before = movesLooked;
        int plain;
        if (root[i].cpid == king_val) { plain = kingTaken + maxdepth + 1; movesLooked++; }
        else plain = plain_min(maxdepth);
        int seen = movesLooked - before;
        int pruned = root[i].cpid == king_val ? plain : minimax_min(maxdepth, -10000, 10000);
        movesLooked = before + seen;  // count the plain search only
        if (plain != pruned) failures++;
        if (plain > best) { best = plain; bestMove = i; }
        retractMove(root[i]);
      }
      if (root.size() > 1) plainTotal += movesLooked;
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
      // an only move is played without a search
      if (root.size() > 1) {
        if (at == string::npos) failures++;
        else prunedTotal += stol(quiet.str().substr(at + 18));
        positions++;
      }
    }
    cout.rdbuf(screen);
  }

  const struct { const char* name; bool (*check)(); } cases[] = {
    {"the only legal move is played", playsOnlyMove},
    {"the move list is fresh each turn", listIsFresh},
    {"no move off the board", stopsAtTheEdge},
    {"the king is kept out of danger", keepsItsKing},
    {"the human king is taken", takesTheKing},
  };
  for (const auto& c : cases) {
    cout.rdbuf(quiet.rdbuf());
    bool ok = c.check();
    cout.rdbuf(screen);
    if (!ok) {
      cout << "FAIL: " << c.name << "\n";
      failures++;
    }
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
