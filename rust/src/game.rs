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
    let turn = match input.number()? {
        // anything that is not a number counts as 0, as it always has
        Read::Got(0) | Read::Wrong | Read::End => COMPUTER,
        Read::Got(1) => HUMAN,
        Read::Got(_) => return writeln!(out, "Invalid Input"),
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
            Read::End => {
                writeln!(out)?;
                return Ok(None);
            }
            Read::Got(name) => {
                if let Some(&m) = moves.iter().find(|m| m.name() == name) {
                    return Ok(Some(m));
                }
            }
            Read::Wrong => {}
        }
        write!(out, "\nIllegal Move\n")?;
    }
}

enum Read<T> {
    Got(T),
    Wrong,
    End,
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

    fn skip_line(&mut self) -> io::Result<()> {
        while let Some(c) = self.peek()? {
            self.source.consume(1);
            if c == b'\n' {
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

    fn number(&mut self) -> io::Result<Read<i32>> {
        let mut text = String::new();
        let mut next = self.skip_space()?;
        while let Some(c) = next {
            if !(c.is_ascii_digit() || text.is_empty() && (c == b'-' || c == b'+')) {
                break;
            }
            // no answer needs more digits, and a long one must not fill the memory
            if text.len() < 12 {
                text.push(c as char);
            }
            self.source.consume(1);
            next = self.peek()?;
        }
        Ok(match text.parse() {
            Ok(number) => Read::Got(number),
            Err(_) if next.is_none() && !text.ends_with(|c: char| c.is_ascii_digit()) => Read::End,
            Err(_) => Read::Wrong,
        })
    }

    /// Two squares, as C3C4 or c3 c4.
    fn typed_move(&mut self) -> io::Result<Read<String>> {
        let mut name = String::new();
        for _ in 0..2 {
            let Some(letter) = self.skip_space()? else {
                return Ok(Read::End);
            };
            self.source.consume(1);
            match self.number()? {
                Read::Got(row) => name += &format!("{}{row}", letter.to_ascii_uppercase() as char),
                Read::Wrong => return Ok(Read::Wrong),
                Read::End => return Ok(Read::End),
            }
        }
        Ok(Read::Got(name))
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
