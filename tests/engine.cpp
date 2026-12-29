// The search of Scyther.cpp with a clock, for matches at equal time per move
// (rust/examples/versus.rs). It looks 1, 2, 3... half-moves ahead and answers
// with the best move of the last round it finished. Build it with
// tests/build_engine.sh, which makes timed.cpp: Scyther.cpp with a call to
// tick() at the top of applyMove().
//
// Things to know when reading the results: a round cut short is thrown away, as
// this search does not try the last best move first; it stops at 19 half-moves
// even with time left; and it counts every move it makes, the capture of a king
// too, where the Rust engine counts the positions it looks at.
//
// Input, repeated: "computer" or "human", milliseconds, 48 squares as in probe.cpp.
// Output: the move, the last finished depth, positions looked at.
#include <chrono>
#include <cstring>

struct OutOfTime {};
long long positions = 0;
bool mayStop = false;
std::chrono::steady_clock::time_point deadline;

void tick() {
  positions++;
  if (mayStop && positions % 1024 == 0 && std::chrono::steady_clock::now() >= deadline)
    throw OutOfTime();
}

#define main game_main
#include "timed.cpp"
#undef main
#include <string>

// findBestMove for either side, as probe.cpp does it.
mData best(bool computer, int ply, int& value) {
  if (computer) return minimaxMoves[ply][findBestMove(ply, value)];
  minimaxMoves[ply].clear();
  getHumanLegalMovesDepth(ply);
  mData found = minimaxMoves[ply][0];
  value = 10000;
  for (size_t i = 0; i < minimaxMoves[ply].size(); i++) {
    mData m = minimaxMoves[ply][i];
    applyMove(m);
    int result = m.cpid == king_val_c ? -kingTaken - ply : minimax_max(ply - 1, -10000, value);
    retractMove(m);
    if (result < value) {
      value = result;
      found = m;
    }
  }
  return found;
}

int main() {
  const string pieces = "KBRNPkbrnp";
  string side, board;
  int ms;
  while (cin >> side >> ms >> board && board.size() == size_t(rows * cols)) {
    auto start = std::chrono::steady_clock::now();
    deadline = start + std::chrono::milliseconds(ms);
    int kept[rows][cols];
    for (int i = 0; i < rows; i++)
      for (int j = 0; j < cols; j++) {
        size_t at = pieces.find(board[(rows - 1 - i) * cols + j]);
        kept[i][j] = at == string::npos ? 0 : at < 5 ? int(at) + 1 : -(int(at) - 4);
      }
    memcpy(b, kept, sizeof b);
    positions = 0;
    movesLooked = 0;  // nothing here reads it, but it must not overflow
    mayStop = false;
    mData found = mData();
    int depth = 0;
    try {
      while (depth < 19) {
        int value;
        mData m = best(side == "computer", depth + 1, value);
        found = m;
        depth++;
        if (abs(value) >= kingTaken) break;  // the end is in sight, more depth cannot help
        mayStop = true;
      }
    } catch (OutOfTime) {
    }
    cout << char('A' + found.sy) << found.sx + 1 << char('A' + found.ey) << found.ex + 1
         << " " << depth << " " << positions << endl;
  }
  return 0;
}
