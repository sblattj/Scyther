//! Play Morphe against the engine: `scyther [SECONDS]`, 1 second a move if not given.

use scyther::{board::Board, game, search::Engine};
use std::io::{self, ErrorKind};
use std::process::ExitCode;
use std::time::Duration;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let time = match (args.next().as_deref().unwrap_or("1").parse(), args.next()) {
        (Ok(seconds), None) => Duration::try_from_secs_f64(seconds).ok(),
        _ => None,
    };
    let Some(time) = time else {
        eprintln!("usage: scyther [SECONDS]   thinking time for each move, 1 if not given");
        return ExitCode::from(2);
    };
    let mut engine = Engine::new(1 << 22);
    let pick = |board: &Board| {
        let found = engine.search(board, Some(time), usize::MAX);
        (
            found.best.expect("only asked when there is a move"),
            found.positions,
        )
    };
    match game::play(io::stdin().lock(), io::stdout().lock(), pick) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}
