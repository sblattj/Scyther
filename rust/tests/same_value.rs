//! The search against plain minimax, which looks at every line and remembers
//! nothing: the same value at a fixed depth, and a move that is worth it.
//!
//! It is done in two steps, as playing every capture out from every last position
//! would never end: first the value of a position with no depth left (depth 0),
//! then the search above it.

use scyther::board::{Board, Move, COMPUTER, HUMAN, KING};
use scyther::search::{judge, Engine, SURE, WIN};
use std::time::Duration;

/// More lines than this in one position fail the test: pick other positions.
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

/// Both kings and one to three other pieces a side, anywhere. Most lines from
/// here end in a win or a loss, which the frozen positions seldom reach.
fn endgames(count: usize) -> impl Iterator<Item = Board> {
    let mut seed = 1u64;
    let mut pick = move |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    std::iter::from_fn(move || {
        let mut squares = ['-'; 48];
        for side in ["kbrnp", "KBRNP"] {
            for piece in 0..2 + pick(3) {
                let square = loop {
                    let square = pick(48);
                    if squares[square] == '-' {
                        break square;
                    }
                };
                let kind = if piece == 0 { 0 } else { 1 + pick(4) };
                squares[square] = side.as_bytes()[kind] as char;
            }
        }
        Board::parse(&squares.iter().collect::<String>(), pick(2))
    })
    .take(count)
}

/// Compares every position at `deepest`, then at each depth below it, so
/// that the table is full of deeper looks at the very same positions.
fn compare(positions: impl Iterator<Item = Board>, deepest: usize) {
    // both keep their table from one position to the next, as in a game; the
    // small one is always full
    let mut engines = [Engine::new(1 << 20), Engine::new(64)];
    let mut plain = Plain {
        engine: Engine::new(1),
        engine_from: 0,
        too_many: TOO_MANY,
        looked: 0,
    };
    let (mut count, mut different, mut lines, mut looked_at, mut decided) = (0, 0, 0, 0, 0);
    for mut board in positions {
        for depth in (1..=deepest).rev() {
            plain.looked = 0;
            let value = plain.value(&mut board, depth, 0).expect("few enough lines");
            lines += plain.looked;
            decided += usize::from(value.abs() >= SURE);
            for engine in &mut engines {
                let found = engine.search(&board, None, depth);
                looked_at += found.positions;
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
        }
        count += 1;
    }
    println!(
        "depth {deepest} to 1: {count} positions compared, {different} different; \
         {decided} of the values are wins or losses; \
         {lines} lines in plain minimax, {} positions in the search",
        looked_at / 2
    );
    assert_eq!(different, 0);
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
fn depth_2_to_1() {
    compare(positions(1), 2);
}

#[test]
fn depth_3_to_1() {
    compare(positions(8), 3);
}

#[test]
fn depth_4_to_1() {
    compare(positions(100), 4);
}

#[test]
fn depth_5_to_1() {
    compare(positions(500), 5);
}

/// Plays on from each endgame, so that the table still holds the wins and losses
/// seen from the moves before, counted from other positions, as in a game.
fn played_on(start: Board) -> impl Iterator<Item = Board> {
    let mut engine = Engine::new(1 << 12);
    std::iter::successors(Some(start), move |board| {
        let best = engine.search(board, None, 2).best?;
        if best.takes_king() {
            return None;
        }
        let mut next = board.clone();
        next.make(best);
        Some(next)
    })
    .take(6)
}

#[test]
fn endgames_5_to_1() {
    compare(endgames(100).flat_map(played_on), 5);
}

/// The value of each legal move, `depth` half-moves ahead with the move itself.
fn worths(engine: &mut Engine, board: &Board, depth: usize) -> Vec<(Move, i32)> {
    let worth = |m: Move| {
        if m.takes_king() {
            return WIN;
        }
        let mut after = board.clone();
        after.make(m);
        -match depth {
            1 => engine.settled(&after, 0),
            _ => engine.search(&after, None, depth - 1).value,
        }
    };
    let moves = board.moves();
    let values: Vec<i32> = moves.iter().copied().map(worth).collect();
    moves.into_iter().zip(values).collect()
}

/// A search stopped by the clock answers with a best move of the last round it
/// finished, or with one that the next round had already found to be better.
#[test]
fn cut_short() {
    let mut engine = Engine::new(1 << 12);
    let mut fixed = Engine::new(1 << 18);
    let mut plain = Plain {
        engine: Engine::new(1),
        engine_from: 0,
        too_many: TOO_MANY,
        looked: 0,
    };
    let (mut cut, mut newer) = (0, 0);
    for (i, mut board) in positions(10).enumerate() {
        // from no time at all to 2 ms, so that rounds stop anywhere
        let time = Duration::from_micros(i as u64 % 21 * 100);
        let found = engine.search(&board, Some(time), usize::MAX);
        assert!(found.depth >= 1);
        let Some(best) = found.best else {
            assert!(board.moves().is_empty());
            continue;
        };
        let last = worths(&mut fixed, &board, found.depth);
        let top = last.iter().map(|&(_, worth)| worth).max().unwrap();
        if !last.contains(&(best, top)) {
            let next = worths(&mut fixed, &board, found.depth + 1);
            let worth_next = |m: Move| next.iter().find(|&&(n, _)| n == m).unwrap().1;
            let better = last
                .iter()
                .any(|&(m, worth)| worth == top && worth_next(best) > worth_next(m));
            assert!(better, "{best:?} after depth {}: {board:?}", found.depth);
            newer += 1;
        }
        cut += usize::from(found.value.abs() < SURE);
        for depth in [2, 1] {
            plain.looked = 0;
            let value = plain.value(&mut board, depth, 0).expect("few enough lines");
            let found = engine.search(&board, None, depth);
            assert_eq!(found.value, value, "depth {depth}: {board:?}");
        }
    }
    println!("{cut} searches cut short, {newer} with a better move from the unfinished round");
    assert!(cut > 0);
}
