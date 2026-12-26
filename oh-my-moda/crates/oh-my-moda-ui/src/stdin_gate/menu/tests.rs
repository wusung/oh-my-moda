use super::*;

#[test]
fn single_keys_answer() {
    for (keys, want) in [
        ("\r", Press::Enter),
        ("\n", Press::Enter),
        ("1", Press::Number(0)),
        ("9", Press::Number(8)),
        ("\x1b[A", Press::Move(-1)),
        ("\x1bOB", Press::Move(1)),
        ("\x0e\x0e", Press::Move(2)),
        ("\x1b[B\x1b[B\x1b[A", Press::Move(1)),
        ("\x04", Press::Eof),
    ] {
        assert_eq!(classify(keys.as_bytes()), want, "{keys:?}");
    }
}

#[test]
fn other_keys_do_nothing() {
    for keys in ["y", "n", " ", "0", "字", "\x7f", "\t", "\x1b[C", "\x1b[1;5A", "\x1b[3~", "\x1bx", "\x1bOP"] {
        assert_eq!(classify(keys.as_bytes()), Press::Nothing, "{keys:?}");
    }
}

/// FR-316-19：貼上與一次送達的多個字不算回答，結尾的 Enter 也一樣。
#[test]
fn bursts_and_pastes_are_drafts() {
    for keys in ["1 more thing", "11", "1\r", "y\r", "\x1b[B\r", "1\x1b[B", "\x1b[200~1\x1b[201~", "\x1b[200~", "\x1b[200~1", "字字", "\x1b[A1"] {
        assert_eq!(classify(keys.as_bytes()), Press::Draft, "{keys:?}");
    }
}
