// The whole game, started from a chosen position. tests/run.sh makes game.cpp
// from Scyther.cpp with the calls to setup() in main() sent to test_setup().
#include "game.cpp"
#include <string>

// SCYTHER_BOARD is 48 squares, row 8 first, written as the game draws them.
void test_setup() {
  const std::string pieces = "KBRNPkbrnp";
  const char* board = getenv("SCYTHER_BOARD");
  for (int i = 0; i < rows; i++)
    for (int j = 0; j < cols; j++) {
      char c = board[(rows - 1 - i) * cols + j];
      int at = pieces.find(c);
      b[i][j] = c == '-' ? 0 : at < 5 ? at + 1 : -(at - 4);
    }
}
