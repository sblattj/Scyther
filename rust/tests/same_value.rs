//! The search against plain minimax, which looks at every line and remembers
//! nothing: the same value at a fixed depth, and a move that is worth it.
//!
//! It is done in two steps, as playing every capture out from every last position
//! would never end: first the value of a position with no depth left (depth 0),
//! then the search above it.

use scyther::board::{Board, COMPUTER, HUMAN, KING};
use scyther::search::{judge, Engine, WIN};

/// A position with more lines than this is left out, and counted.
const TOO_MANY: u64 = 3_000_000;
/// The same for a position whose captures are all played out.
const TOO_MANY_CAPTURES: u64 = 100_000;

struct Plain {
    /// Gives the value of a position with no depth left, from `engine_from`
    /// half-moves into a line on. Before that, captures are played out here too.
    engine: Engine,
    engine_from: usize,
    too_many: u64,
    looked: u64,
}

impl Plain {
    /// The value for the side to move, or nothing when there are too many lines.
    fn value(&mut self, board: &mut Board, depth: usize, ply: usize) -> Option<i32> {
        self.looked += 1;
        if self.looked > self.too_many {
            return None;
        }
        if depth == 0 && ply >= self.engine_from {
            return Some(self.engine.settled(board, ply));
        }
        let moves = board.moves();
        let mut best = ply as i32 - WIN;
        let mut only_captures = false;
        if depth == 0 {
            let (theirs, attacked) = board.reach(1 - board.turn);
            let in_danger = attacked & board.squares(board.turn, KING) != 0;
            if !in_danger && !moves.is_empty() {
                best = judge(board, moves.len() as i32, theirs);
                only_captures = true;
            }
        }
        for m in moves {
            if m.takes_king() {
                best = best.max(WIN - ply as i32 - 1);
            } else if m.is_capture() || !only_captures {
                board.make(m);
                let value = self.value(board, depth.saturating_sub(1), ply + 1);
                board.undo(m);
                best = best.max(-value?);
            }
        }
        Some(best)
    }
}

/// Every `step`th frozen position.
fn positions(step: usize) -> impl Iterator<Item = Board> {
    include_str!("cases.txt").lines().step_by(step).map(|case| {
        let mut words = case.split(' ');
        let turn = if words.next() == Some("h") {
            HUMAN
        } else {
            COMPUTER
        };
        Board::parse(words.next().unwrap(), turn).unwrap()
    })
}

fn compare(step: usize, depth: usize) {
    // both keep their table from one position to the next, as in a game; the
    // small one is always full
    let mut engines = [Engine::new(1 << 20), Engine::new(64)];
    let mut plain = Plain {
        engine: Engine::new(1),
        engine_from: 0,
        too_many: TOO_MANY,
        looked: 0,
    };
    let (mut count, mut skipped, mut different, mut plain_total, mut total) = (0, 0, 0, 0, 0);
    for mut board in positions(step) {
        plain.looked = 0;
        let Some(value) = plain.value(&mut board, depth, 0) else {
            skipped += 1;
            continue;
        };
        plain_total += plain.looked;
        for engine in &mut engines {
            let found = engine.search(&board, None, depth);
            total += found.positions;
            let worth = found.best.map(|m| {
                if m.takes_king() {
                    return WIN - 1;
                }
                board.make(m);
                plain.looked = 0;
                let after = -plain.value(&mut board, depth - 1, 1).unwrap();
                board.undo(m);
                after
            });
            let same = found.value == value
                && worth.map_or(board.moves().is_empty(), |worth| worth == value);
            if !same {
                println!(
                    "different at depth {depth}: {board:?} plain {value} search {} {worth:?}",
                    found.value
                );
                different += 1;
            }
        }
        count += 1;
    }
    println!(
        "depth {depth}: {count} positions compared, {different} different, {skipped} too big; \
         {plain_total} lines in plain minimax, {} positions in the search",
        total / 2
    );
    assert_eq!(different, 0);
    assert_eq!(skipped, 0);
}

#[test]
fn depth_0() {
    let mut engine = Engine::new(1);
    let mut plain = Plain {
        engine: Engine::new(1),
        engine_from: 0,
        too_many: 0,
        looked: 0,
    };
    let (mut whole, mut partly) = (0, 0);
    for mut board in positions(1) {
        (plain.engine_from, plain.too_many, plain.looked) = (usize::MAX, TOO_MANY_CAPTURES, 0);
        let value = plain.value(&mut board, 0, 0);
        if value.is_some() {
            whole += 1;
        } else {
            // too many trades to play out: every line for three half-moves, the
            // engine's own value after that
            (plain.engine_from, plain.too_many) = (3, u64::MAX);
            partly += 1;
        }
        let value = value.or_else(|| plain.value(&mut board, 0, 0)).unwrap();
        assert_eq!(engine.settled(&board, 0), value, "{board:?}");
    }
    println!("depth 0: {whole} positions compared to the end, {partly} three half-moves deep, 0 different");
    assert!(whole > 1000);
}

#[test]
fn depth_1_and_2() {
    compare(1, 1);
    compare(3, 2);
}

#[test]
fn depth_3() {
    compare(20, 3);
}

#[test]
fn depth_4() {
    compare(100, 4);
}

#[test]
fn depth_5() {
    compare(500, 5);
}
