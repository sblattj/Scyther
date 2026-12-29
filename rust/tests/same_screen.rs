//! The text game against recorded games of the C++ version, byte for byte. The
//! computer's moves are read from the recording, as this engine picks its own.

use scyther::game::play;
use std::path::Path;

fn after<'a>(screen: &'a str, label: &'a str) -> impl Iterator<Item = &'a str> {
    screen
        .lines()
        .filter_map(move |line| line.strip_prefix(label))
}

#[test]
fn same_screen_as_the_cpp_version() {
    let mut games = 0;
    for entry in
        std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/screens")).unwrap()
    {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "in") {
            continue;
        }
        let typed = std::fs::read(&path).unwrap();
        let expected = std::fs::read_to_string(path.with_extension("out")).unwrap();
        let mut picks = after(&expected, "Computer Makes Move: ");
        let mut looked_at = after(&expected, "Moves Considered: ");
        let mut out = Vec::new();
        play(&typed[..], &mut out, |board| {
            // an only move is played without asking, and has no count
            let m = picks
                .find_map(|name| board.moves().into_iter().find(|m| m.name() == name))
                .expect("the recording has a move for this position");
            (m, looked_at.next().unwrap().parse().unwrap())
        })
        .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            expected,
            "{}",
            path.display()
        );
        games += 1;
    }
    println!("{games} recorded games, all the same");
    assert!(games >= 11);
}
