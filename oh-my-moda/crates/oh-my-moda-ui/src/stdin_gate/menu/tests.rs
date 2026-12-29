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
    Asking { cursor, editing: None, field: field::Field::new(false), drafting: false, cleared: None }
}

fn menu_yes_no() -> Menu {
    Menu { question: "Proceed?".into(), options: vec!["Yes".into(), "No".into()], back_tab: None, amendable: Amendable::YesNo, rule: None, inline_text: None }
}

/// FR-316-10：Shift+Tab 選定第 2 項；沒有對應項時不作用，之後按 `1` 仍選 `Yes`。
#[test]
fn back_tab_selects_its_item_only_when_present() {
    let host = dummy_host();
    assert_eq!(classify(b"\x1b[Z"), Press::BackTab);
    let mut menu = menu_yes_no();
    menu.back_tab = Some(1);
    let mut asking = fresh(0);
    assert_eq!(asking.press(&host, b"\x1b[Z", &menu, None).unwrap(), Some(AskResult::Chosen { item: 1, text: None }));
    let mut asking = fresh(0);
    menu.back_tab = None;
    assert_eq!(asking.press(&host, b"\x1b[Z", &menu, None).unwrap(), None);
    assert_eq!(asking.press(&host, b"1", &menu, None).unwrap(), Some(AskResult::Chosen { item: 0, text: None }));
}

/// Tab 在 Yes 開始附加說明，Enter 送出文字。
#[test]
fn tab_starts_amend_and_enter_submits_text() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    let mut asking = fresh(0); // 游標在 Yes
    // Tab 開始編輯（不立即選中）。
    assert_eq!(asking.press(&host, b"\t", &menu, None).unwrap(), None);
    assert!(asking.editing.is_some());
    assert_eq!(asking.field.text(), "");
    // 輸入文字。
    assert_eq!(asking.press(&host, b"also z", &menu, None).unwrap(), None);
    assert_eq!(asking.field.text(), "also z");
    // Enter 送出。
    assert_eq!(
        asking.press(&host, b"\r", &menu, None).unwrap(),
        Some(AskResult::Chosen { item: 0, text: Some("also z".into()) })
    );
}

/// 說明為空字串等於沒有附加。
#[test]
fn empty_amend_is_none() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    let mut asking = fresh(0);
    assert_eq!(asking.press(&host, b"\t", &menu, None).unwrap(), None);
    assert_eq!(asking.press(&host, b"\r", &menu, None).unwrap(), Some(AskResult::Chosen { item: 0, text: None }));
}

/// 在 No 開始附加說明。
#[test]
fn amend_on_no_also_works() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    let mut asking = fresh(1); // 游標在 No
    assert_eq!(asking.press(&host, b"\t", &menu, None).unwrap(), None);
    assert_eq!(asking.press(&host, b"use y", &menu, None).unwrap(), None);
    assert_eq!(
        asking.press(&host, b"\r", &menu, None).unwrap(),
        Some(AskResult::Chosen { item: 1, text: Some("use y".into()) })
    );
}

/// 游標不在 Yes/No 時 Tab 不作用。
#[test]
fn tab_not_amendable_when_not_yes_no() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    menu.amendable = Amendable::None;
    let mut asking = fresh(0);
    assert_eq!(asking.press(&host, b"\t", &menu, None).unwrap(), None);
    assert!(asking.editing.is_none());
}

/// 規則項：單一可見字元開始修改規則，Enter 送出。
#[test]
fn rule_item_single_char_starts_edit() {
    let host = dummy_host();
    let mut menu = Menu { question: "Proceed?".into(), options: vec!["Yes".into(), "Yes, and don't ask again for: ./mytool x *".into()], back_tab: None, amendable: Amendable::YesNo, rule: Some((1, "./mytool x *".into())), inline_text: None };
    let mut asking = fresh(1); // 游標在規則項
    assert_eq!(asking.press(&host, b"y", &menu, None).unwrap(), None);
    assert!(asking.editing.is_some());
    assert_eq!(asking.field.text(), "./mytool x *y"); // 預填初始文字 + 新字元
    assert_eq!(
        asking.press(&host, b"\r", &menu, None).unwrap(),
        Some(AskResult::Chosen { item: 1, text: Some("./mytool x *y".into()) })
    );
}

/// 規則檢查失敗：留在詢問，不送出。
#[test]
fn rule_check_invalid_stays() {
    let host = dummy_host();
    let mut menu = Menu { question: "Proceed?".into(), options: vec!["Yes".into(), "Yes, and don't ask again for: ./mytool x *".into()], back_tab: None, amendable: Amendable::YesNo, rule: Some((1, "./mytool x *".into())), inline_text: None };
    let check = |rule: &str| if rule.contains("bad") { Err("語法無效".into()) } else { Ok(()) };
    let mut asking = fresh(1);
    assert_eq!(asking.press(&host, b"bad", &menu, Some(&check)).unwrap(), None);
    assert_eq!(
        asking.press(&host, b"\r", &menu, Some(&check)).unwrap(),
        Some(AskResult::RuleInvalid { reason: "語法無效".into() })
    );
    // 編輯未離開，文字保留。
    assert!(asking.editing.is_some());
    assert_eq!(asking.field.text(), "./mytool x *bad");
}

/// 規則清空後 Enter 只核准這一次，不存檔（text 為 None）。
#[test]
fn rule_cleared_enter_approves_once() {
    let host = dummy_host();
    let mut menu = Menu { question: "Proceed?".into(), options: vec!["Yes".into(), "Yes, and don't ask again for: ./mytool x *".into()], back_tab: None, amendable: Amendable::YesNo, rule: Some((1, "./mytool x *".into())), inline_text: None };
    let mut asking = fresh(1);
    assert_eq!(asking.press(&host, b"\t", &menu, None).unwrap(), None); // 編輯開始（預填）
    assert_eq!(asking.press(&host, b"\x7f\x7f\x7f\x7f\x7f\x7f\x7f\x7f\x7f\x7f", &menu, None).unwrap(), None); // 退格清空
    // 退格多於字元長度後 text 為空。
    assert_eq!(asking.field.text(), "");
    assert_eq!(
        asking.press(&host, b"\r", &menu, None).unwrap(),
        Some(AskResult::Chosen { item: 1, text: None })
    );
}

/// 數字在編輯時是文字，不是選項（K6）。
#[test]
fn digits_are_text_when_editing_rule() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    menu.rule = Some((1, "r".into()));
    let mut asking = fresh(1);
    assert_eq!(asking.press(&host, b"1", &menu, None).unwrap(), None);
    assert_eq!(asking.field.text(), "r1");
}

/// 對照：游標在 Yes 時 `1` 立即選定。
#[test]
fn number_selects_when_not_editing() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    let mut asking = fresh(0);
    assert_eq!(asking.press(&host, b"1", &menu, None).unwrap(), Some(AskResult::Chosen { item: 0, text: None }));
    // 選項只有 2 項，`9` 超出不作用。
    assert_eq!(asking.press(&host, b"9", &menu, None).unwrap(), None);
}

/// ↑↓ 離開編輯並移動游標，文字保留，回到該項仍在。
#[test]
fn move_keeps_edited_text() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    menu.amendable = Amendable::YesNo;
    let mut asking = fresh(0);
    assert_eq!(asking.press(&host, b"\t", &menu, None).unwrap(), None);
    assert_eq!(asking.press(&host, b"hi", &menu, None).unwrap(), None);
    assert_eq!(asking.field.text(), "hi");
    // ↑ 離開編輯，移到 No。
    assert_eq!(asking.press(&host, b"\x1b[A", &menu, None).unwrap(), None);
    assert!(asking.editing.is_none());
    assert_eq!(asking.cursor, 1);
    assert_eq!(asking.field.text(), "hi"); // 文字保留
    // 回到 Yes 繼續打字（說明要再按 Tab）。
    assert_eq!(asking.cursor, 1);
}

/// Ctrl+D 在編輯時沒有作用。
#[test]
fn ctrl_d_noop_when_editing() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    menu.amendable = Amendable::YesNo;
    let mut asking = fresh(0);
    assert_eq!(asking.press(&host, b"\t", &menu, None).unwrap(), None);
    assert_eq!(asking.press(&host, b"\x04", &menu, None).unwrap(), None);
    assert_eq!(asking.field.text(), "");
}

/// Esc 中斷整個詢問。
#[test]
fn esc_cancels_during_edit() {
    let host = dummy_host();
    let mut menu = menu_yes_no();
    menu.amendable = Amendable::YesNo;
    let mut asking = fresh(0);
    assert_eq!(asking.press(&host, b"\t", &menu, None).unwrap(), None);
    assert_eq!(asking.press(&host, b"hi", &menu, None).unwrap(), None);
    assert!(asking.press(&host, b"\x1b", &menu, None).is_err());
}
