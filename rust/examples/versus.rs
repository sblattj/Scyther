//! Plays this engine against the C++ one at the same time per move.
//!
//!   sh tests/build_engine.sh /tmp/cpp_engine
//!   cd rust && cargo run --release --example versus -- /tmp/cpp_engine MS OPENINGS [SEED]
//!
//! Every opening is a few random moves and is played twice, once from each side.
//! The two engines never think at the same time.

use scyther::board::{Board, Move, COMPUTER, HUMAN, KING};
use scyther::search::Engine;
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

struct Cpp {
    child: Child,
    to: ChildStdin,
    from: BufReader<ChildStdout>,
}

impl Cpp {
    fn start(path: &str) -> Cpp {
        let mut child = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the C++ engine");
        let (to, from) = (
            child.stdin.take().unwrap(),
            BufReader::new(child.stdout.take().unwrap()),
        );
        Cpp { child, to, from }
    }

    fn pick(&mut self, board: &Board, ms: u64) -> (Move, usize, u64) {
        let side = if board.turn == HUMAN {
            "human"
        } else {
            "computer"
        };
        writeln!(self.to, "{side} {ms} {}", text(board)).unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        let words: Vec<&str> = line.split_whitespace().collect();
        let m = board
            .moves()
            .into_iter()
            .find(|m| m.name() == words[0])
            .expect("a legal move");
        (m, words[1].parse().unwrap(), words[2].parse().unwrap())
    }
}

impl Drop for Cpp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn text(board: &Board) -> String {
    (0..8)
        .rev()
        .flat_map(|row| (0..6).map(move |col| board.letter(row * 6 + col)))
        .collect()
}

/// The same game with the board turned half way round and the sides swapped.
fn mirror(text: &str) -> String {
    let swap = |c: char| match c.is_ascii_uppercase() {
        true => c.to_ascii_lowercase(),
        false => c.to_ascii_uppercase(),
    };
    text.chars().rev().map(swap).collect()
}

#[derive(Default)]
struct Tally {
    moves: u64,
    depth: u64,
    positions: u64,
    time: Duration,
}

impl Tally {
    fn add(&mut self, depth: usize, positions: u64, time: Duration) {
        self.moves += 1;
        self.depth += depth as u64;
        self.positions += positions;
        self.time += time;
    }

    fn print(&self, name: &str) {
        let moves = self.moves.max(1) as f64;
        println!(
            "{name}: {:.1} half-moves ahead, {:.2} million positions a second, {:.1} ms a move",
            self.depth as f64 / moves,
            self.positions as f64 / self.time.as_secs_f64() / 1e6,
            self.time.as_secs_f64() * 1000.0 / moves
        );
    }
}

/// A game not yet over after 2 to 7 random moves.
fn opening(seed: &mut u64) -> Board {
    let mut pick = |n: usize| {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (*seed >> 33) as usize % n
    };
    loop {
        let mut board = Board::start(pick(2));
        for _ in 0..2 + pick(6) {
            let moves = board.moves();
            if moves.is_empty() || board.count(board.turn, KING) == 0 {
                break;
            }
            board.make(moves[pick(moves.len())]);
        }
        let moves = board.moves();
        let kings = board.count(HUMAN, KING) + board.count(COMPUTER, KING) == 2;
        if kings && !moves.is_empty() && !moves.iter().any(|m| m.takes_king()) {
            return board;
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize| args.get(i).and_then(|n| n.parse::<u64>().ok());
    let (Some(ms), Some(openings)) = (number(1), number(2)) else {
        eprintln!("usage: versus CPP_ENGINE MS OPENINGS [SEED]");
        std::process::exit(2);
    };
    let mut seed = number(3).unwrap_or(1);
    let mut cpp = Cpp::start(&args[0]);
    let (mut rust_tally, mut cpp_tally) = (Tally::default(), Tally::default());
    // wins and losses by the side this engine had
    let mut results = [[0u32; 2]; 2];
    let mut both = [0u32; 3];
    let mut used = HashSet::new();
    let mut half_moves = 0u64;

    while used.len() < openings as usize {
        let first = opening(&mut seed);
        let same = (mirror(&text(&first)), 1 - first.turn);
        if used.contains(&same) || !used.insert((text(&first), first.turn)) {
            continue;
        }
        let mut won = 0;
        for ours in [HUMAN, COMPUTER] {
            let mut board = first.clone();
            let mut engine = Engine::new(1 << 22);
            let winner = loop {
                if board.count(board.turn, KING) == 0 || board.moves().is_empty() {
                    break 1 - board.turn;
                }
                let start = Instant::now();
                let m = if board.turn == ours {
                    let found = engine.search(&board, Some(Duration::from_millis(ms)), usize::MAX);
                    rust_tally.add(found.depth, found.positions, start.elapsed());
                    found.best.unwrap()
                } else {
                    let (m, depth, positions) = cpp.pick(&board, ms);
                    cpp_tally.add(depth, positions, start.elapsed());
                    m
                };
                board.make(m);
                half_moves += 1;
            };
            results[ours][usize::from(winner != ours)] += 1;
            won += usize::from(winner == ours);
        }
        both[won] += 1;
        if used.len() % 10 == 0 {
            eprintln!(
                "{} openings, rust {} : {} c++",
                used.len(),
                results[0][0] + results[1][0],
                results[0][1] + results[1][1]
            );
        }
    }

    let (won, lost) = (results[0][0] + results[1][0], results[0][1] + results[1][1]);
    println!("{ms} ms a move, {openings} openings, {} games", won + lost);
    println!("Rust won {won}, drew 0 (the game has no draws), lost {lost}");
    println!(
        "  as the human side: {} won, {} lost",
        results[HUMAN][0], results[HUMAN][1]
    );
    println!(
        "  as the computer side: {} won, {} lost",
        results[COMPUTER][0], results[COMPUTER][1]
    );
    println!(
        "  openings won from both sides {}, one each {}, lost from both {}",
        both[2], both[1], both[0]
    );
    println!(
        "  {:.1} half-moves a game after the opening",
        half_moves as f64 / (won + lost) as f64
    );
    rust_tally.print("Rust");
    cpp_tally.print("C++");
    println!("The C++ side is the search of Scyther.cpp, one half-move deeper each round until");
    println!("the time is up; the game itself always looks 5 ahead. The speeds are not the same");
    println!("unit: C++ counts moves made, Rust positions looked at. Rust also plays captures");
    println!("out past the depth shown.");
}
