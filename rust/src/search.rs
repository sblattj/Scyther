//! Picks a move: alpha-beta, one half-move deeper each round until the time is
//! up, with a table of the positions already seen.
//!
//! The value of a position depends only on the position and the depth. The table,
//! the move order and the pruning change how fast it is found, never what it is;
//! `tests/same_value.rs` holds them to that.

use crate::board::{
    bits, Board, Move, BISHOP, COLS, HUMAN, KING, KNIGHT, NOTHING, PAWN, ROOK, SQUARES,
};
use std::time::{Duration, Instant};

/// Winning right now. A win `n` half-moves away is worth `WIN - n`.
pub const WIN: i32 = 30_000;
/// Anything past this is a win that was seen to the end.
pub const SURE: i32 = WIN - 1_000;

/// No line is searched deeper than this. A game cannot last as long.
const MAX_PLY: usize = 512;

// What things are worth to the side that has them.
const PIECE: i32 = 100;
const PAWN_WORTH: i32 = 30;
const MOVE: i32 = 4;
/// A step the king still has left. With no other move left, these decide the game.
const KING_STEP: i32 = 6;

/// How good the position looks to the side to move, without looking ahead.
/// `mine` and `theirs` are how many moves each side has.
pub fn judge(board: &Board, mine: i32, theirs: i32) -> i32 {
    let side = |side: usize| {
        let pieces: i32 = [BISHOP, ROOK, KNIGHT]
            .iter()
            .map(|&kind| board.count(side, kind))
            .sum();
        let steps: i32 = bits(board.squares(side, KING))
            .map(|king| {
                (if side == HUMAN {
                    king % COLS
                } else {
                    COLS - 1 - king % COLS
                }) as i32
            })
            .sum();
        pieces * PIECE + board.count(side, PAWN) * PAWN_WORTH + steps * KING_STEP
    };
    side(board.turn) - side(1 - board.turn) + (mine - theirs) * MOVE
}

#[derive(Clone, Copy, PartialEq)]
enum Bound {
    Exact,
    AtLeast,
    AtMost,
}

/// What an earlier look at a position found.
#[derive(Clone, Copy)]
struct Seen {
    hash: u64,
    /// The best move's squares, or 0, 0.
    from: u8,
    to: u8,
    /// Wins count from this position, not from the start of the search.
    value: i16,
    depth: u8,
    bound: Bound,
    round: u8,
}

const NOT_SEEN: Seen = Seen {
    hash: 0,
    from: 0,
    to: 0,
    value: 0,
    depth: 0,
    bound: Bound::AtMost,
    round: 0,
};

pub struct Found {
    /// The move to play, or nothing when there is no legal move.
    pub best: Option<Move>,
    /// For the side to move.
    pub value: i32,
    /// Half-moves looked ahead in the last finished round.
    pub depth: usize,
    /// Positions looked at.
    pub positions: u64,
}

pub struct Engine {
    seen: Vec<[Seen; 2]>,
    round: u8,
    /// Moves of every position on the current line, one after the other, each
    /// with its place in the order.
    moves: Vec<(i32, Move)>,
    /// Quiet moves that were too good for the other side to allow, by ply.
    killers: Vec<[Option<Move>; 2]>,
    /// How often a quiet move was, by side, kind and target square.
    history: [[[i32; SQUARES]; 5]; 2],
    best: Option<Move>,
    positions: u64,
    deadline: Option<Instant>,
    stopped: bool,
}

impl Engine {
    /// `size` is the number of positions to remember, rounded up to a power of
    /// two. Each takes 16 bytes.
    pub fn new(size: usize) -> Engine {
        Engine {
            seen: vec![[NOT_SEEN; 2]; size.div_ceil(2).next_power_of_two()],
            round: 0,
            moves: Vec::with_capacity(4096),
            killers: vec![[None; 2]; MAX_PLY],
            history: [[[0; SQUARES]; 5]; 2],
            best: None,
            positions: 0,
            deadline: None,
            stopped: false,
        }
    }

    /// The best move found within `time`, looking at most `max_depth` half-moves
    /// ahead. Depth 1 is always finished.
    pub fn search(&mut self, board: &Board, time: Option<Duration>, max_depth: usize) -> Found {
        let mut board = board.clone();
        let start = Instant::now();
        self.round = self.round.wrapping_add(1);
        self.killers.fill([None; 2]);
        self.history
            .iter_mut()
            .flatten()
            .flatten()
            .for_each(|n| *n /= 8);
        self.moves.clear();
        self.best = None;
        self.positions = 0;
        self.stopped = false;
        self.deadline = None;

        let mut found = Found {
            best: None,
            value: -WIN,
            depth: 0,
            positions: 0,
        };
        for depth in 1..=max_depth.clamp(1, 255) {
            let value = self.look(&mut board, depth, 0, -WIN, WIN);
            // a round cut short tried last round's best move first, so any move
            // it put in front is better
            found.best = self.best;
            if self.stopped {
                break;
            }
            found.value = value;
            found.depth = depth;
            // a win or loss within reach does not change with more depth
            if value.abs() >= WIN - depth as i32 {
                break;
            }
            // a time too long for the clock is no limit
            self.deadline = time.and_then(|time| start.checked_add(time));
        }
        found.positions = self.positions;
        found
    }

    /// The value of a position with no depth left, `ply` half-moves into a line.
    pub fn settled(&mut self, board: &Board, ply: usize) -> i32 {
        self.deadline = None;
        self.stopped = false;
        self.settle(&mut board.clone(), ply, -WIN, WIN)
    }

    /// The value of the position to the side to move, `depth` half-moves ahead.
    /// At or below `alpha`, or at or above `beta`, it is only a bound.
    fn look(
        &mut self,
        board: &mut Board,
        depth: usize,
        ply: usize,
        mut alpha: i32,
        beta: i32,
    ) -> i32 {
        if depth == 0 {
            return self.settle(board, ply, alpha, beta);
        }
        if self.out_of_time() {
            return 0;
        }

        let mut first = None;
        if ply == 0 {
            first = self.best.map(|m| (m.from, m.to));
        } else if let Some(seen) = self.recall(board.hash) {
            first = Some((seen.from, seen.to));
            let value = from_here(seen.value as i32, ply);
            if holds_at(&seen, depth) {
                match seen.bound {
                    Bound::Exact => return value,
                    Bound::AtLeast if value >= beta => return value,
                    Bound::AtMost if value <= alpha => return value,
                    _ => {}
                }
            }
        }

        let start = self.moves.len();
        if let Some(m) = self.list(board, ply, first) {
            self.moves.truncate(start);
            if ply == 0 {
                self.best = Some(m);
            }
            return WIN - ply as i32 - 1;
        }
        let end = self.moves.len();
        let mut best = ply as i32 - WIN; // no move: lost
        let mut best_move = None;
        let was = alpha;
        for i in start..end {
            let m = self.next(i, end);
            board.make(m);
            let mut value;
            if i == start {
                value = -self.look(board, depth - 1, ply + 1, -beta, -alpha);
            } else {
                // ask only whether it beats the best so far, then by how much
                value = -self.look(board, depth - 1, ply + 1, -alpha - 1, -alpha);
                if value > alpha && value < beta {
                    value = -self.look(board, depth - 1, ply + 1, -beta, -alpha);
                }
            }
            board.undo(m);
            if self.stopped {
                break;
            }
            if value > best || best_move.is_none() {
                best = value;
                best_move = Some(m);
                if ply == 0 {
                    self.best = best_move;
                }
            }
            alpha = alpha.max(best);
            if alpha >= beta {
                if !m.is_capture() {
                    self.remember_quiet(board.turn, m, ply, depth);
                }
                break;
            }
        }
        self.moves.truncate(start);
        if self.stopped {
            return 0;
        }
        let bound = if best >= beta {
            Bound::AtLeast
        } else if best > was {
            Bound::Exact
        } else {
            Bound::AtMost
        };
        self.remember(board.hash, best_move, to_here(best, ply), depth, bound);
        best
    }

    /// The value once the depth is used up: plays captures out, and gets a king
    /// out of danger, so it never judges a position in the middle of a trade.
    fn settle(&mut self, board: &mut Board, ply: usize, mut alpha: i32, beta: i32) -> i32 {
        if self.out_of_time() {
            return 0;
        }
        let (theirs, attacked) = board.reach(1 - board.turn);
        let in_danger = attacked & board.squares(board.turn, KING) != 0;
        let start = self.moves.len();
        if self.list(board, ply, None).is_some() {
            self.moves.truncate(start);
            return WIN - ply as i32 - 1;
        }
        let end = self.moves.len();
        let mut best = ply as i32 - WIN;
        if !in_danger && end > start {
            best = judge(board, (end - start) as i32, theirs);
        }
        alpha = alpha.max(best);
        for i in start..end {
            if alpha >= beta {
                break;
            }
            let m = self.next(i, end);
            if !in_danger && !m.is_capture() {
                break; // captures come first
            }
            board.make(m);
            let value = -self.settle(board, ply + 1, -beta, -alpha);
            board.undo(m);
            if self.stopped {
                break;
            }
            best = best.max(value);
            alpha = alpha.max(best);
        }
        self.moves.truncate(start);
        best
    }

    fn out_of_time(&mut self) -> bool {
        self.positions += 1;
        if self.positions.is_multiple_of(1024) {
            self.stopped |= self
                .deadline
                .is_some_and(|deadline| Instant::now() >= deadline);
        }
        self.stopped
    }

    /// Adds the legal moves to `self.moves`, or returns the one that takes the king.
    fn list(&mut self, board: &Board, ply: usize, first: Option<(u8, u8)>) -> Option<Move> {
        let killers = self.killers[ply];
        let history = &self.history[board.turn];
        let moves = &mut self.moves;
        let mut wins = None;
        board.each_move(|m| {
            let order = if m.takes_king() {
                wins = Some(m);
                0
            } else if first == Some((m.from, m.to)) {
                i32::MAX
            } else if m.is_capture() {
                // the most valuable victim first, taken by the cheapest piece
                let worth = |kind: u8| if kind == PAWN as u8 { 0 } else { 2 };
                (1 << 30) + worth(m.captured) * 4 - worth(m.kind)
            } else if killers.contains(&Some(m)) {
                1 << 29
            } else {
                history[m.kind as usize][m.to as usize]
            };
            moves.push((order, m));
        });
        wins
    }

    /// Brings the best of the moves from `i` on to the front and returns it.
    fn next(&mut self, i: usize, end: usize) -> Move {
        let mut best = i;
        for j in i + 1..end {
            if self.moves[j].0 > self.moves[best].0 {
                best = j;
            }
        }
        self.moves.swap(i, best);
        self.moves[i].1
    }

    fn remember_quiet(&mut self, side: usize, m: Move, ply: usize, depth: usize) {
        debug_assert_eq!(m.captured, NOTHING as u8);
        if self.killers[ply][0] != Some(m) {
            self.killers[ply][1] = self.killers[ply][0];
            self.killers[ply][0] = Some(m);
        }
        let count = &mut self.history[side][m.kind as usize][m.to as usize];
        *count = (*count + (depth * depth) as i32).min(1 << 28);
    }

    fn recall(&self, hash: u64) -> Option<Seen> {
        let slots = &self.seen[hash as usize & (self.seen.len() - 1)];
        slots
            .iter()
            .find(|seen| seen.hash == hash && seen.depth > 0)
            .copied()
    }

    /// Each position has two places. The first is for the deepest look of this
    /// search; the second takes what is pushed out of it or was not deep enough.
    /// A new look at the position in the first place always replaces the old one.
    fn remember(&mut self, hash: u64, best: Option<Move>, value: i32, depth: usize, bound: Bound) {
        let (from, to) = best.map_or((0, 0), |m| (m.from, m.to));
        let new = Seen {
            hash,
            from,
            to,
            value: value as i16,
            depth: depth as u8,
            bound,
            round: self.round,
        };
        let at = hash as usize & (self.seen.len() - 1);
        let slots = &mut self.seen[at];
        if slots[0].hash == hash || slots[0].round != self.round || slots[0].depth <= new.depth {
            if slots[0].hash != hash {
                slots[1] = slots[0];
            }
            slots[0] = new;
        } else {
            slots[1] = new;
        }
    }
}

/// Whether an earlier look says what a look `depth` half-moves ahead would.
/// It does at the same depth, and when it is about a win or loss that both see
/// to the end: that is a fact of the game, not of the depth.
fn holds_at(seen: &Seen, depth: usize) -> bool {
    let end = WIN - (seen.value as i32).abs();
    seen.depth as usize == depth || end <= depth.min(seen.depth as usize) as i32
}

/// Wins are kept counted from the position itself, as it can come up at any ply.
fn to_here(value: i32, ply: usize) -> i32 {
    if value.abs() < SURE {
        value
    } else {
        value + ply as i32 * value.signum()
    }
}

fn from_here(value: i32, ply: usize) -> i32 {
    if value.abs() < SURE {
        value
    } else {
        value - ply as i32 * value.signum()
    }
}
