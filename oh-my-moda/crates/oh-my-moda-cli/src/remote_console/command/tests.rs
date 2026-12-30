use super::*;

#[test]
fn numbers_are_required_and_nothing_is_guessed() {
    for (line, command) in [
        ("allow 3\n", Command::Allow(3)),
        ("allow #3", Command::Allow(3)),
        ("  stop   3 ", Command::Stop(3)),
        ("y 12", Command::Yes(12)),
        ("yes 12", Command::Yes(12)),
        ("n 12", Command::No(12)),
        ("no 12", Command::No(12)),
        ("list", Command::List),
        ("help", Command::Help),
    ] {
        assert_eq!(parse(line), Ok(Some(command)), "{line}");
    }
    assert_eq!(parse(" \n"), Ok(None));
    for line in ["y", "y y", "y 1 2", "y -1", "Y 1", "allow", "allow all", "1", "ok", "list 1"] {
        assert!(parse(line).is_err(), "{line}");
    }
}
