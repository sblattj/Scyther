//! The board and the move finder. The rules are written out in RULES.md.
//!
//! Square 0 is A1, 5 is F1, 47 is F8. A set of squares is one `u64`, a bit per
//! square. Every move of every piece comes from one table of lines (`LINES`),
//! built from `STEPS` when the program is compiled.

pub const COLS: usize = 6;
pub const ROWS: usize = 8;
pub const SQUARES: usize = COLS * ROWS;

/// The human plays up the board, the computer down.
pub const HUMAN: usize = 0;
pub const COMPUTER: usize = 1;

pub const KING: usize = 0;
pub const BISHOP: usize = 1;
pub const ROOK: usize = 2;
pub const KNIGHT: usize = 3;
pub const PAWN: usize = 4;
pub const KINDS: usize = 5;
/// The `captured` of a move that takes nothing.
pub const NOTHING: usize = 5;

/// What each kind turns into after it moves.
const BECOMES: [usize; KINDS] = [KING, KNIGHT, BISHOP, ROOK, PAWN];

const LETTERS: [&[u8; KINDS]; 2] = [b"kbrnp", b"KBRNP"];

/// Steps as (rows up, columns right), in the order moves are listed. A pawn's
/// row step is turned round for the computer.
const STEPS: [&[(i32, i32)]; KINDS] = [
    &[(0, 1), (0, -1)],
    &[(1, 1), (1, -1), (-1, 1), (-1, -1)],
    &[(1, 0), (0, 1), (-1, 0), (0, -1)],
    &[
        (2, 1),
        (1, 2),
        (1, -2),
        (2, -1),
        (-1, 2),
        (-2, 1),
        (-2, -1),
        (-1, -2),
    ],
    &[(1, 0), (1, 1), (1, -1)],
];

/// The squares a piece passes in one direction, up to the edge.
#[derive(Clone, Copy)]
struct Line {
    squares: u64,
    /// Square numbers grow along the line.
    rising: bool,
    /// The piece may stop on an empty square of this line.
    quiet: bool,
    /// The piece may capture the first piece it meets.
    takes: bool,
}

const NO_LINE: Line = Line {
    squares: 0,
    rising: false,
    quiet: false,
    takes: false,
};

/// Lines by side, kind and square. Lines that leave the board at once are left
/// out, and `NO_LINE` fills the rest.
static LINES: [[[[Line; 8]; SQUARES]; KINDS]; 2] = build_lines();

const fn build_lines() -> [[[[Line; 8]; SQUARES]; KINDS]; 2] {
    let mut lines = [[[[NO_LINE; 8]; SQUARES]; KINDS]; 2];
    let mut at = 0;
    while at < 2 * KINDS * SQUARES {
        let (side, kind, from) = (at / SQUARES / KINDS, at / SQUARES % KINDS, at % SQUARES);
        let forward = if side == HUMAN { 1 } else { -1 };
        let slides = kind == BISHOP || kind == ROOK;
        let (mut step, mut used) = (0, 0);
        while step < STEPS[kind].len() {
            let (mut up, right) = STEPS[kind][step];
            if kind == PAWN {
                up *= forward;
            }
            let mut squares = 0;
            let mut row = (from / COLS) as i32 + up;
            let mut col = (from % COLS) as i32 + right;
            while row >= 0 && row < ROWS as i32 && col >= 0 && col < COLS as i32 {
                squares |= 1 << (row * COLS as i32 + col);
                if !slides {
                    break;
                }
                row += up;
                col += right;
            }
            if squares != 0 {
                lines[side][kind][from][used] = Line {
                    squares,
                    rising: up * COLS as i32 + right > 0,
                    quiet: match kind {
                        KING => right == -forward,
                        ROOK => up != -forward,
                        PAWN => right == 0,
                        _ => up * forward > 0,
                    },
                    takes: kind != PAWN || right != 0,
                };
                used += 1;
            }
            step += 1;
        }
        at += 1;
    }
    lines
}

/// A random number per side, kind and square, and one for whose turn it is.
/// A position's `hash` is the xor of those that apply.
static KEYS: [[[u64; SQUARES]; KINDS]; 2] = build_keys();
const TURN_KEY: u64 = random(0);

const fn random(n: u64) -> u64 {
    let mut x = (n + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

const fn build_keys() -> [[[u64; SQUARES]; KINDS]; 2] {
    let mut keys = [[[0; SQUARES]; KINDS]; 2];
    let mut at = 0;
    while at < 2 * KINDS * SQUARES {
        keys[at / SQUARES / KINDS][at / SQUARES % KINDS][at % SQUARES] = random(at as u64 + 1);
        at += 1;
    }
    keys
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub kind: u8,
    pub captured: u8,
}

impl Move {
    pub fn is_capture(self) -> bool {
        self.captured != NOTHING as u8
    }

    pub fn takes_king(self) -> bool {
        self.captured == KING as u8
    }

    /// As typed in the game, C3C4.
    pub fn name(self) -> String {
        square_name(self.from) + &square_name(self.to)
    }
}

pub fn square_name(square: u8) -> String {
    let (row, col) = (square / COLS as u8, square % COLS as u8);
    format!("{}{}", (b'A' + col) as char, row + 1)
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Board {
    /// Where each side's pieces of each kind stand.
    pieces: [[u64; KINDS]; 2],
    /// Where each side's pieces stand.
    all: [u64; 2],
    pub turn: usize,
    pub hash: u64,
}

impl Board {
    pub fn start(turn: usize) -> Board {
        Board::parse("-K----NBRRBN--PP----------------pp--nbrrbn----k-", turn).unwrap()
    }

    /// Reads 48 squares, row 8 first, the way the game draws them. White space
    /// is skipped.
    pub fn parse(text: &str, turn: usize) -> Option<Board> {
        let mut board = Board {
            pieces: [[0; KINDS]; 2],
            all: [0; 2],
            turn,
            hash: turn as u64 * TURN_KEY,
        };
        let mut count = 0;
        for c in text.bytes().filter(|c| !c.is_ascii_whitespace()) {
            if count == SQUARES {
                return None;
            }
            let square = (ROWS - 1 - count / COLS) * COLS + count % COLS;
            count += 1;
            if c != b'-' {
                let side = usize::from(c.is_ascii_uppercase());
                let kind = LETTERS[side].iter().position(|&letter| letter == c)?;
                board.flip(side, kind, square);
            }
        }
        (count == SQUARES).then_some(board)
    }

    pub fn letter(&self, square: usize) -> char {
        for (side, letters) in LETTERS.iter().enumerate() {
            if self.all[side] >> square & 1 == 1 {
                return letters[self.kind_at(side, square)] as char;
            }
        }
        '-'
    }

    pub fn count(&self, side: usize, kind: usize) -> i32 {
        self.pieces[side][kind].count_ones() as i32
    }

    pub fn squares(&self, side: usize, kind: usize) -> u64 {
        self.pieces[side][kind]
    }

    #[inline(always)]
    fn kind_at(&self, side: usize, square: usize) -> usize {
        let pieces = &self.pieces[side];
        (KING..PAWN)
            .find(|&kind| pieces[kind] >> square & 1 == 1)
            .unwrap_or(PAWN)
    }

    /// Puts a piece on an empty square, or takes that piece off it.
    #[inline(always)]
    fn flip(&mut self, side: usize, kind: usize, square: usize) {
        self.pieces[side][kind] ^= 1 << square;
        self.all[side] ^= 1 << square;
        self.hash ^= KEYS[side][kind][square];
    }

    /// The move finder. Calls `found` for every line of every piece of `side`:
    /// starting square, kind, empty squares it can move to, whether those are
    /// nearest first in rising order, and the square it can capture on.
    #[inline(always)]
    fn find(&self, side: usize, mut found: impl FnMut(usize, usize, u64, bool, u64)) {
        let enemy = self.all[1 - side];
        let taken = self.all[side] | enemy;
        for from in bits(self.all[side]) {
            let kind = self.kind_at(side, from);
            for line in &LINES[side][kind][from] {
                if line.squares == 0 {
                    break;
                }
                let met = line.squares & taken;
                let (first, open) = if met == 0 {
                    (0, line.squares)
                } else if line.rising {
                    let first = met & met.wrapping_neg();
                    (first, line.squares & (first - 1))
                } else {
                    let first = 1 << (63 - met.leading_zeros());
                    (first, line.squares & !(first | (first - 1)))
                };
                let quiet = if line.quiet { open } else { 0 };
                let capture = if line.takes { first & enemy } else { 0 };
                found(from, kind, quiet, line.rising, capture);
            }
        }
    }

    /// Hands every legal move to `add`, in the game's order.
    #[inline(always)]
    pub fn each_move(&self, mut add: impl FnMut(Move)) {
        let enemy = 1 - self.turn;
        self.find(self.turn, |from, kind, mut quiet, rising, capture| {
            let mut to = |square: u32, captured: usize| {
                add(Move {
                    from: from as u8,
                    to: square as u8,
                    kind: kind as u8,
                    captured: captured as u8,
                })
            };
            while quiet != 0 {
                let square = if rising {
                    quiet.trailing_zeros()
                } else {
                    63 - quiet.leading_zeros()
                };
                quiet ^= 1 << square;
                to(square, NOTHING);
            }
            if capture != 0 {
                let square = capture.trailing_zeros();
                to(square, self.kind_at(enemy, square as usize));
            }
        });
    }

    pub fn moves(&self) -> Vec<Move> {
        let mut moves = Vec::with_capacity(64);
        self.each_move(|m| moves.push(m));
        moves
    }

    /// How many moves `side` has, and the squares it can capture on.
    pub fn reach(&self, side: usize) -> (i32, u64) {
        let (mut count, mut captures) = (0, 0);
        self.find(side, |_, _, quiet, _, capture| {
            count += (quiet.count_ones() + u32::from(capture != 0)) as i32;
            captures |= capture;
        });
        (count, captures)
    }

    pub fn make(&mut self, m: Move) {
        let (side, kind) = (self.turn, m.kind as usize);
        if m.is_capture() {
            self.flip(1 - side, m.captured as usize, m.to as usize);
        }
        self.flip(side, kind, m.from as usize);
        self.flip(side, BECOMES[kind], m.to as usize);
        self.turn = 1 - side;
        self.hash ^= TURN_KEY;
    }

    /// Takes back the last move made.
    pub fn undo(&mut self, m: Move) {
        self.turn = 1 - self.turn;
        self.hash ^= TURN_KEY;
        let (side, kind) = (self.turn, m.kind as usize);
        self.flip(side, BECOMES[kind], m.to as usize);
        self.flip(side, kind, m.from as usize);
        if m.is_capture() {
            self.flip(1 - side, m.captured as usize, m.to as usize);
        }
    }
}

/// The squares of a set, lowest first.
pub fn bits(mut set: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if set == 0 {
            return None;
        }
        let square = set.trailing_zeros() as usize;
        set &= set - 1;
        Some(square)
    })
}
