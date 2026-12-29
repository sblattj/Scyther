//! The text game, with the same screen and the same commands as Scyther.cpp.

use crate::board::{square_name, Board, Move, COLS, COMPUTER, HUMAN, KING, ROWS, SQUARES};
use std::io::{self, BufRead, Write};

/// Plays one game. Returns when it is over or the input ends. `pick` gives the
/// computer's move and how many positions it looked at; it is not asked when
/// there is only one move.
pub fn play(
    input: impl BufRead,
    mut out: impl Write,
    pick: impl FnMut(&Board) -> (Move, u64),
) -> io::Result<()> {
    let mut input = Input { source: input };
    write!(out, "\n0: Computer goes first\n1: Human goes first\n")?;
    out.flush()?;
    // anything that is not a number counts as 0, as it always has
    let turn = match input.number()?.value {
        0 => COMPUTER,
        1 => HUMAN,
        _ => return writeln!(out, "Invalid Input"),
    };
    play_from(Board::start(turn), &mut input, &mut out, pick)
}

fn play_from(
    mut board: Board,
    input: &mut Input<impl BufRead>,
    out: &mut impl Write,
    mut pick: impl FnMut(&Board) -> (Move, u64),
) -> io::Result<()> {
    if board.turn == HUMAN {
        draw(out, &board)?;
    }
    loop {
        let moves = board.moves();
        show_moves(out, &board, &moves)?;
        let human = board.turn == HUMAN;
        if moves.is_empty() {
            if !human {
                draw(out, &board)?;
            }
            return writeln!(out, "\nYOU {}", if human { "LOSE" } else { "WIN" });
        }
        let chosen = if human {
            match ask_move(input, out, &moves)? {
                Some(m) => m,
                None => return Ok(()),
            }
        } else {
            let m = if moves.len() == 1 {
                moves[0]
            } else {
                let (m, looked_at) = pick(&board);
                writeln!(out, "\nMoves Considered: {looked_at}")?;
                m
            };
            write!(out, "\nComputer Makes Move: {}", m.name())?;
            // the same move for an opponent whose board is the other way round
            let turned = |square: u8| square_name(SQUARES as u8 - 1 - square);
            write!(out, "\nTranslation: {}{}\n\n", turned(m.from), turned(m.to))?;
            m
        };
        board.make(chosen);
        draw(out, &board)?;
        if board.count(board.turn, KING) == 0 {
            return writeln!(out, "\nYOU {}", if human { "WIN" } else { "LOSE" });
        }
    }
}

fn draw(out: &mut impl Write, board: &Board) -> io::Result<()> {
    for row in (0..ROWS).rev() {
        write!(out, "{} ", row + 1)?;
        for col in 0..COLS {
            write!(out, "{} ", board.letter(row * COLS + col))?;
        }
        writeln!(out)?;
    }
    writeln!(out, "  A B C D E F")
}

fn show_moves(out: &mut impl Write, board: &Board, moves: &[Move]) -> io::Result<()> {
    for m in moves {
        let capture = if m.is_capture() { " Capture" } else { "" };
        writeln!(
            out,
            "{} {}{capture}",
            board.letter(m.from as usize),
            m.name()
        )?;
    }
    Ok(())
}

/// Asks until the answer is a legal move. Nothing when the input ends.
fn ask_move(
    input: &mut Input<impl BufRead>,
    out: &mut impl Write,
    moves: &[Move],
) -> io::Result<Option<Move>> {
    loop {
        write!(out, "\nInput Move: ")?;
        out.flush()?;
        input.skip_line()?;
        match input.typed_move()? {
            Typed::End => {
                writeln!(out)?;
                return Ok(None);
            }
            Typed::Move(name) => {
                if let Some(&m) = moves.iter().find(|m| m.name() == name) {
                    return Ok(Some(m));
                }
            }
            Typed::Wrong => {}
        }
        write!(out, "\nIllegal Move\n")?;
    }
}

enum Typed {
    /// Two squares, legal or not.
    Move(String),
    Wrong,
    End,
}

/// What reading a number from the input came to.
struct Number {
    /// 0 when it was not a number, the nearest `i32` when it was too big.
    value: i32,
    good: bool,
    /// The input ended with it.
    end: bool,
}

/// Reads the way the C++ game does: spaces and new lines before a letter or a
/// number do not matter, and what is left of a line is dropped before each move.
struct Input<R> {
    source: R,
}

impl<R: BufRead> Input<R> {
    fn peek(&mut self) -> io::Result<Option<u8>> {
        Ok(self.source.fill_buf()?.first().copied())
    }

    /// Drops the rest of the line, or 256 characters of a longer one.
    fn skip_line(&mut self) -> io::Result<()> {
        for _ in 0..256 {
            let next = self.peek()?;
            self.source.consume(usize::from(next.is_some()));
            if matches!(next, None | Some(b'\n')) {
                break;
            }
        }
        Ok(())
    }

    fn skip_space(&mut self) -> io::Result<Option<u8>> {
        while let Some(c) = self.peek()? {
            if !c.is_ascii_whitespace() && c != 0x0b {
                return Ok(Some(c));
            }
            self.source.consume(1);
        }
        Ok(None)
    }

    fn number(&mut self) -> io::Result<Number> {
        let mut next = self.skip_space()?;
        let minus = next == Some(b'-');
        if minus || next == Some(b'+') {
            self.source.consume(1);
            next = self.peek()?;
        }
        let mut value = 0i64;
        let mut digits = false;
        while let Some(c @ b'0'..=b'9') = next {
            digits = true;
            let digit = i64::from(c - b'0');
            // far past any i32, more digits change nothing
            value = (value * 10 + digit).min(1 << 40);
            self.source.consume(1);
            next = self.peek()?;
        }
        if minus {
            value = -value;
        }
        let near = value.clamp(i32::MIN.into(), i32::MAX.into());
        Ok(Number {
            value: near as i32,
            good: digits && near == value,
            end: next.is_none(),
        })
    }

    /// Two squares, as C3C4 or c3 c4.
    fn typed_move(&mut self) -> io::Result<Typed> {
        let mut name = String::new();
        for _ in 0..2 {
            let Some(letter) = self.skip_space()? else {
                return Ok(Typed::End);
            };
            self.source.consume(1);
            let row = self.number()?;
            if !row.good {
                return Ok(if row.end { Typed::End } else { Typed::Wrong });
            }
            name += &format!("{}{}", letter.to_ascii_uppercase() as char, row.value);
        }
        Ok(Typed::Move(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays from a position with the first legal move as the computer's pick,
    /// and returns the last line of the screen.
    fn end_of(squares: &str, turn: usize, typed: &str) -> String {
        let mut out = Vec::new();
        let mut input = Input {
            source: typed.as_bytes(),
        };
        let board = Board::parse(squares, turn).unwrap();
        play_from(board, &mut input, &mut out, |board| (board.moves()[0], 1)).unwrap();
        String::from_utf8(out)
            .unwrap()
            .lines()
            .last()
            .unwrap()
            .to_string()
    }

    // the positions of tests/run.sh
    #[test]
    fn having_no_move_loses() {
        let end = end_of(
            "-----K ------ ------ ------ ------ ------ --P--- k-----",
            COMPUTER,
            "",
        );
        assert_eq!(end, "YOU LOSE");
        let end = end_of(
            "-----K ------ ------ ------ ------ ------ ------ k-----",
            COMPUTER,
            "",
        );
        assert_eq!(end, "YOU WIN");
        let end = end_of(
            "-K---- ------ ------ R----- ------ ------ ------ -k----",
            HUMAN,
            "\nb1a1\n",
        );
        assert_eq!(end, "YOU LOSE");
        let end = end_of(
            "-----K ------ ------ ------ ------ ------ ------ --k---",
            HUMAN,
            "\nc1b1\n",
        );
        assert_eq!(end, "YOU WIN");
    }
}
