//! The move finder against the answers of the C++ version. `cases.txt` was
//! written by `tests/freeze.cpp`; its format is described there. Set
//! SCYTHER_CASES to a file to check another set.

use scyther::board::{Board, COMPUTER, HUMAN};

fn cases() -> String {
    match std::env::var("SCYTHER_CASES") {
        Ok(path) => std::fs::read_to_string(path).unwrap(),
        Err(_) => include_str!("cases.txt").to_string(),
    }
}

fn count_lines(board: &mut Board, depth: usize) -> u64 {
    let moves = board.moves();
    if depth == 1 {
        return moves.len() as u64;
    }
    let mut count = 0;
    for m in moves {
        if !m.takes_king() {
            board.make(m);
            count += count_lines(board, depth - 1);
            board.undo(m);
        }
    }
    count
}

fn text(board: &Board) -> String {
    (0..8)
        .rev()
        .flat_map(|row| (0..6).map(move |col| row * 6 + col))
        .map(|s| board.letter(s))
        .collect()
}

#[test]
fn same_moves_and_counts_as_the_cpp_version() {
    let (mut positions, mut different, mut lines) = (0, 0, 0);
    for case in cases().lines() {
        let (question, expected) = case.split_once(" |").unwrap();
        let mut words = question.split(' ');
        let turn = if words.next() == Some("h") {
            HUMAN
        } else {
            COMPUTER
        };
        let squares = words.next().unwrap();
        let mut board = Board::parse(squares, turn).unwrap();
        assert_eq!(text(&board), squares);
        let before = board.clone();

        let found: String = board
            .moves()
            .iter()
            .map(|m| format!(" {}", m.name()))
            .collect();
        let mut same = found == expected;
        for (i, count) in words.enumerate() {
            let count: u64 = count.parse().unwrap();
            same &= count_lines(&mut board, i + 1) == count;
            lines += count;
        }
        assert_eq!(board, before, "undo has to put everything back");
        if !same {
            println!("different: {case}\n    found:{found}");
            different += 1;
        }
        positions += 1;
    }
    println!("{positions} positions, {lines} lines of play, {different} different");
    assert_eq!(different, 0);
    assert!(positions > 1000);
}

#[test]
fn reach_counts_the_moves_of_either_side() {
    for case in cases().lines() {
        let squares = case.split(' ').nth(1).unwrap();
        for turn in [HUMAN, COMPUTER] {
            let board = Board::parse(squares, turn).unwrap();
            let moves = board.moves();
            let captures = moves
                .iter()
                .filter(|m| m.is_capture())
                .fold(0, |set, m| set | 1 << m.to);
            assert_eq!(board.reach(turn), (moves.len() as i32, captures));
        }
    }
}

#[test]
fn half_a_turn_and_swapped_sides_is_the_same_game() {
    for case in cases().lines() {
        let squares = case.split(' ').nth(1).unwrap();
        let turned: String = squares
            .chars()
            .rev()
            .map(|c| {
                if c.is_uppercase() {
                    c.to_ascii_lowercase()
                } else {
                    c.to_ascii_uppercase()
                }
            })
            .collect();
        for turn in [HUMAN, COMPUTER] {
            let mut moves: Vec<_> = Board::parse(squares, turn)
                .unwrap()
                .moves()
                .iter()
                .map(|m| (47 - m.from, 47 - m.to))
                .collect();
            let mut other: Vec<_> = Board::parse(&turned, 1 - turn)
                .unwrap()
                .moves()
                .iter()
                .map(|m| (m.from, m.to))
                .collect();
            moves.sort();
            other.sort();
            assert_eq!(moves, other);
        }
    }
}

#[test]
fn the_hash_belongs_to_the_position_not_the_way_there() {
    let mut board = Board::start(HUMAN);
    let mut seed = 7u64;
    for _ in 0..200 {
        let moves = board.moves();
        if moves.is_empty() || (0..2).any(|side| board.count(side, 0) == 0) {
            board = Board::start(HUMAN);
            continue;
        }
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        board.make(moves[(seed >> 33) as usize % moves.len()]);
        assert_eq!(board, Board::parse(&text(&board), board.turn).unwrap());
    }
}
