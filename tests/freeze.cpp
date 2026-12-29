// Writes the reference cases the Rust version is checked against. Every answer
// comes from the rules in Scyther.cpp.
//
//   c++ -O2 -o /tmp/freeze tests/freeze.cpp
//   /tmp/freeze 60 12 1 > rust/tests/cases.txt     random games, engine games, seed
//
// One position per line:
//   side board counts | moves
// side is c or h (who is to move). board is 48 squares, row 8 first, as in
// probe.cpp. counts are the number of ways to play 1, 2, 3... half-moves from
// there: a line of play ends when a king is taken. moves are in the game's order.
#define main game_main
#include "../Scyther.cpp"
#undef main
#include <iostream>
#include <set>
#include <sstream>
#include <string>

unsigned long long seed;
int pick(int n) {
  seed = seed * 6364136223846793005ULL + 1442695040888963407ULL;
  return int((seed >> 33) % n);
}

void listMoves(bool computer, int d) {
  minimaxMoves[d].clear();
  if (computer) getComputerLegalMovesDepth(d);
  else getHumanLegalMovesDepth(d);
}

long long countLines(bool computer, int d) {
  listMoves(computer, d);
  if (d == 1) return minimaxMoves[1].size();
  long long n = 0;
  for (size_t i = 0; i < minimaxMoves[d].size(); i++) {
    mData m = minimaxMoves[d][i];
    if (m.cpid == king_val || m.cpid == king_val_c) continue;
    applyMove(m);
    n += countLines(!computer, d - 1);
    retractMove(m);
  }
  return n;
}

string boardText() {
  string s;
  for (int i = rows - 1; i >= 0; i--)
    for (int j = 0; j < cols; j++)
      s += b[i][j] == 0 ? '-' : b[i][j] > 0 ? "KBRNP"[b[i][j] - 1] : "kbrnp"[-b[i][j] - 1];
  return s;
}

// The move list the game shows has to be the one its search uses.
void checkShownMoves(bool computer) {
  streambuf* out = cout.rdbuf();
  ostringstream quiet;
  cout.rdbuf(quiet.rdbuf());
  moves.clear();
  moveCount = captureHumanCount = 0;
  if (computer) getComputerLegalMoves();
  else getHumanLegalMoves();
  cout.rdbuf(out);
  const vector<mData>& shown = computer ? cmoves : moves;
  listMoves(computer, 1);
  bool same = shown.size() == minimaxMoves[1].size();
  for (size_t i = 0; same && i < shown.size(); i++) {
    const mData& x = minimaxMoves[1][i];
    same = shown[i].sx == x.sx && shown[i].sy == x.sy && shown[i].ex == x.ex && shown[i].ey == x.ey;
  }
  if (!same) {
    cerr << "the two C++ move lists differ: " << boardText() << "\n";
    exit(1);
  }
  moves.clear();
  cmoves.clear();
  moveCount = moveCountComputer = captureHumanCount = 0;
}

set<string> written;

void write(bool computer, int d) {
  string key = string(computer ? "c " : "h ") + boardText();
  if (!written.insert(key).second) return;
  checkShownMoves(computer);
  cout << key;
  for (int i = 1; i <= d; i++) cout << " " << countLines(computer, i);
  cout << " |";
  listMoves(computer, 1);
  for (const mData& m : minimaxMoves[1])
    cout << " " << char('A' + m.sy) << m.sx + 1 << char('A' + m.ey) << m.ex + 1;
  cout << "\n";
}

void clearBoard() {
  for (int i = 0; i < rows; i++)
    for (int j = 0; j < cols; j++) b[i][j] = 0;
}

// Plays one game from the start and writes every position of it. An engine game
// opens with four random moves, then the C++ search picks for the computer.
void game(bool engine) {
  setup();
  bool computer = pick(2);
  for (int turn = 0;; turn++) {
    write(computer, turn % 8 == 0 ? 4 : 3);
    listMoves(computer, 5);
    if (minimaxMoves[5].empty()) return;
    int at = pick(minimaxMoves[5].size());
    if (engine && computer && turn >= 4) {
      int value;
      at = findBestMove(5, value);
    }
    mData m = minimaxMoves[5][at];
    applyMove(m);
    if (m.cpid == king_val || m.cpid == king_val_c) return;
    computer = !computer;
  }
}

// Each piece on each square: alone, then among random others.
// Kings and pawns land anywhere, the last row included.
void oddPositions() {
  for (int sq = 0; sq < rows * cols; sq++)
    for (int piece = -5; piece <= 5; piece++) {
      if (piece == 0) continue;
      for (int crowd = 0; crowd < 4; crowd++) {
        clearBoard();
        for (int n = 0; n < crowd * 6; n++) b[pick(rows)][pick(cols)] = pick(11) - 5;
        b[sq / cols][sq % cols] = piece;
        write(piece > 0, 3);
      }
    }
}

int main(int argc, char** argv) {
  if (argc != 4) {
    cerr << "usage: freeze RANDOM_GAMES ENGINE_GAMES SEED\n";
    return 1;
  }
  seed = atoll(argv[3]);
  setup();
  write(false, 6);
  write(true, 6);
  for (int i = 0; i < atoi(argv[1]); i++) game(false);
  for (int i = 0; i < atoi(argv[2]); i++) game(true);
  oddPositions();
  return 0;
}
