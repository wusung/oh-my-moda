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

fn dummy_host() -> Host {
    Host { rows_above: |_| None, draw: |_, _| true, idle: || true, absorb: || {} }
}

fn fresh(cursor: usize) -> Asking {
    Asking { cursor, drafting: false, cleared: None }
}

/// FR-316-10：Shift+Tab 選定第 2 項；沒有對應項時不作用，之後按 `1` 仍選 `Yes`。
#[test]
fn back_tab_selects_its_item_only_when_present() {
    let host = dummy_host();
    assert_eq!(classify(b"\x1b[Z"), Press::BackTab);
    assert_eq!(fresh(0).press(&host, b"\x1b[Z", 3, Some(1)).unwrap(), Some(1));
    let mut asking = fresh(0);
    assert_eq!(asking.press(&host, b"\x1b[Z", 2, None).unwrap(), None);
    assert_eq!(asking.press(&host, b"1", 2, None).unwrap(), Some(0));
}

/// FR-316-20、FR-316-19：草稿中或草稿剛清空時，Shift+Tab 只是草稿，不是回答。
#[test]
fn back_tab_while_drafting_or_settling_is_not_an_answer() {
    let host = dummy_host();
    let mut drafting = Asking { cursor: 0, drafting: true, cleared: None };
    assert_eq!(drafting.press(&host, b"\x1b[Z", 3, Some(1)).unwrap(), None);
    let mut settling = Asking { cursor: 0, drafting: false, cleared: Some(std::time::Instant::now()) };
    assert_eq!(settling.press(&host, b"\x1b[Z", 3, Some(1)).unwrap(), None);
    let _ = take_pending_bytes();
}
