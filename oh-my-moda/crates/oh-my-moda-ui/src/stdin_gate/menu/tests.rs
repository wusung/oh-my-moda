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
    Asking { cursor, editor: None, drafting: false, cleared: None }
}

const RULE: usize = 1;
const NO: usize = 2;

/// `Yes`、規則 `x *`、`No`。
fn menu() -> Menu {
    let prefix = "Yes, and don't ask again for: ".to_string();
    Menu {
        question: "Proceed?".into(),
        options: vec!["Yes".into(), format!("{prefix}x *"), "No".into()],
        inputs: vec![Input::Amend(String::new()), Input::Rule { prefix, text: "x *".into() }, Input::Amend(String::new())],
        ..Menu::default()
    }
}

fn check(rule: &str) -> Result<(), String> {
    if rule.contains('(') { Err("bad rule".into()) } else { Ok(()) }
}

/// 逐一送達 `keys`；除了最後一個，都不可以有結果。
#[track_caller]
fn press(asking: &mut Asking, menu: &mut Menu, keys: &[&str]) -> Option<Chosen> {
    let host = dummy_host();
    let (last, before) = keys.split_last().unwrap();
    for key in before {
        assert_eq!(asking.press(&host, key.as_bytes(), menu, &check).unwrap(), None, "{key:?}");
    }
    asking.press(&host, last.as_bytes(), menu, &check).unwrap()
}

/// 由第 `cursor` 項開始，送達 `keys` 的結果。
#[track_caller]
fn answer(cursor: usize, keys: &[&str]) -> Option<(usize, Option<String>)> {
    press(&mut fresh(cursor), &mut menu(), keys).map(|chosen| (chosen.item, chosen.text))
}

fn chosen(item: usize, text: &str) -> Option<(usize, Option<String>)> {
    Some((item, Some(text.to_string())))
}

/// FR-316-10：Shift+Tab 選定第 2 項；沒有對應項時不作用，之後按 `1` 仍選 `Yes`。
#[test]
fn back_tab_selects_its_item_only_when_present() {
    assert_eq!(classify(b"\x1b[Z"), Press::BackTab);
    let mut with = Menu { back_tab: Some(1), options: vec!["Yes".into(), "Accept".into(), "No".into()], ..Menu::default() };
    assert_eq!(press(&mut fresh(0), &mut with, &["\x1b[Z"]), Some(Chosen { item: 1, text: None }));
    assert_eq!(answer(0, &["\x1b[Z", "1"]), Some((0, None)));
}

/// D-443：游標在拒絕項時 Shift+Tab 不選定任何項目，之後 Enter 仍選 `No`；游標在 `Yes` 時照舊。
#[test]
fn d443_back_tab_on_the_deny_item_selects_nothing() {
    let guarded = || Menu { back_tab: Some(RULE), deny_item: Some(NO), ..menu() };
    let at = |cursor, keys: &[&str]| press(&mut fresh(cursor), &mut guarded(), keys).map(|c| (c.item, c.text));
    assert_eq!(at(NO, &["\x1b[Z"]), None);
    assert_eq!(at(NO, &["\x1b[Z", "\r"]), Some((NO, None)));
    assert_eq!(at(0, &["\x1b[Z"]), Some((RULE, Some("x *".to_string()))));
    // 輸入中再按也不選定。
    assert_eq!(at(NO, &["\t", "why", "\x1b[Z"]), None);
    assert_eq!(at(NO, &["\t", "why", "\x1b[Z", "\r"]), chosen(NO, "why"));
}

/// K4、K5：Tab 開始輸入，Enter 送出；輸入中的數字、`y` 與一次送達的多個字都是文字。
#[test]
fn tab_amends_yes_and_no() {
    assert_eq!(answer(0, &["\t", "also z", "\r"]), chosen(0, "also z"));
    assert_eq!(answer(NO, &["\t", "1", "y", " 9 more", "\n"]), chosen(NO, "1y 9 more"));
    assert_eq!(answer(0, &["\t", "!touch pwn", "\r"]), chosen(0, "!touch pwn"));
}

#[test]
fn blank_description_is_none() {
    assert_eq!(answer(0, &["\t", "\r"]), Some((0, None)));
    assert_eq!(answer(NO, &["\t", "  ", "\r"]), Some((NO, None)));
}

/// 只有可附加說明的項目接受 Tab；`Yes` 上的其他字不作用。
#[test]
fn tab_does_nothing_elsewhere() {
    assert_eq!(answer(RULE, &["\t", "\r"]), chosen(RULE, "x *"));
    assert_eq!(answer(0, &["y", " ", "\r"]), Some((0, None)));
    let mut plain = Menu { inputs: Vec::new(), ..menu() };
    assert_eq!(press(&mut fresh(0), &mut plain, &["\t", "1"]), Some(Chosen { item: 0, text: None }));
}

/// K6：在規則項直接打字或退格；`1`、`y` 是文字。對照：游標在 `Yes` 時 `1` 立即選定。
#[test]
fn typing_edits_the_rule() {
    assert_eq!(answer(RULE, &["\x7f", "\x7f", "\r"]), chosen(RULE, "x"));
    assert_eq!(answer(RULE, &["1", "y", "\r"]), chosen(RULE, "x *1y"));
    assert_eq!(answer(RULE, &["\r"]), chosen(RULE, "x *"));
    assert_eq!(answer(0, &["1"]), Some((0, None)));
    assert_eq!(answer(0, &["2"]), chosen(RULE, "x *"));
}

#[test]
fn emptied_rule_has_no_text() {
    assert_eq!(answer(RULE, &["\x7f", "\x7f\x7f", "\r"]), Some((RULE, None)));
}

/// 檢查失敗時留在詢問並顯示原因，改正後可以送出。
#[test]
fn invalid_rule_stays_until_fixed() {
    let (mut asking, mut menu) = (fresh(RULE), menu());
    assert_eq!(press(&mut asking, &mut menu, &["(", "\r"]), None);
    assert_eq!(menu.notice.as_deref(), Some("bad rule"));
    assert_eq!(asking.shown(), Shown::Cursor { index: RULE, editing: true });
    assert_eq!(press(&mut asking, &mut menu, &["\x7f"]), None);
    assert_eq!(menu.notice, None);
    assert_eq!(press(&mut asking, &mut menu, &["\r"]), Some(Chosen { item: RULE, text: Some("x *".into()) }));
}

/// 改過的規則以數字鍵選定時也要檢查。
#[test]
fn number_key_checks_the_rule_too() {
    let (mut asking, mut menu) = (fresh(RULE), menu());
    assert_eq!(press(&mut asking, &mut menu, &["(", "\x1b[A", "2"]), None);
    assert_eq!(menu.notice.as_deref(), Some("bad rule"));
    assert_eq!(asking.shown(), Shown::Cursor { index: RULE, editing: true });
}

/// ↑、↓ 離開編輯，各項的文字分開保留；說明要再按 Tab，規則可以繼續打字。
#[test]
fn text_is_kept_per_option() {
    let (up, down) = ("\x1b[A", "\x1b[B");
    assert_eq!(answer(0, &["\t", "hi", down, "z", up, "\r"]), chosen(0, "hi"));
    assert_eq!(answer(0, &["\t", "hi", down, "z", "\r"]), chosen(RULE, "x *z"));
    assert_eq!(answer(0, &["\t", "hi", down, up, "q", "\t", "!", "\r"]), chosen(0, "hi!"));
    assert_eq!(answer(RULE, &["a", up, down, "b", "\r"]), chosen(RULE, "x *ab"));
}

/// 開始編輯前，貼上與一次送達的多個字進草稿（FR-316-19）；開始後都進該項目。
#[test]
fn bursts_do_not_start_editing() {
    let menu = menu();
    let starts = |item: usize, keys: &str| start_editing(menu.inputs.get(item), keys.as_bytes()).is_some();
    for keys in ["1 more thing", "\x1b[200~1\x1b[201~", "ab", "\x7f\x7f", "1\r", "\r", "\t", "\x1b[C", "\x04"] {
        assert!(!starts(RULE, keys), "{keys:?}");
    }
    assert!(starts(RULE, "1") && starts(RULE, "字") && starts(RULE, "\x7f"));
    assert!(starts(0, "\t") && !starts(0, "\t\t") && !starts(0, "1"));
    assert_eq!(answer(0, &["\t", "\x1b[200~1\r\n2\x1b[201~", "\r"]), chosen(0, "1\n2"));
}

/// 分段送達的貼上內容：單獨送達的 Enter 仍是內容，不會送出。
#[test]
fn enter_inside_a_paste_is_text() {
    assert_eq!(answer(0, &["\t", "\x1b[200~a", "\r", "b\x1b[201~", "\r"]), chosen(0, "a\nb"));
}

#[test]
fn ctrl_d_is_ignored_while_editing_and_esc_cancels() {
    assert_eq!(answer(0, &["\t", "a", "\x04", "\r"]), chosen(0, "a"));
    let host = dummy_host();
    assert!(fresh(0).press(&host, b"\x04", &mut menu(), &check).is_err(), "對照：沒有編輯時 Ctrl+D 結束詢問");
    let (mut asking, mut menu) = (fresh(0), menu());
    press(&mut asking, &mut menu, &["\t", "hi"]);
    assert!(asking.press(&host, b"\x1b", &mut menu, &check).is_err());
}

const BACK_TAB: &str = "\x1b[Z";

/// REQ-407 FR-407-16：指定項上的 Shift+Tab 與 Tab 相同。
#[test]
fn sa441_back_tab_amends_on_its_item() {
    let mut menu = Menu { amend_on_back_tab: Some(0), ..menu() };
    let chosen = press(&mut fresh(0), &mut menu, &[BACK_TAB, "also z", "\r"]).unwrap();
    assert_eq!((chosen.item, chosen.text.as_deref()), (0, Some("also z")));
}

/// 游標在其他項，或沒有指定項時沒有作用：之後的字不會成為附加說明。
#[test]
fn sa441_back_tab_elsewhere_does_nothing() {
    for (target, cursor) in [(Some(0), RULE), (Some(0), NO), (None, 0)] {
        let mut menu = Menu { amend_on_back_tab: target, ..menu() };
        let mut asking = fresh(cursor);
        asking.press(&dummy_host(), BACK_TAB.as_bytes(), &mut menu, &check).unwrap();
        assert!(asking.editor.is_none(), "{target:?} {cursor}");
        assert_eq!(asking.cursor, cursor);
    }
}

/// 有 accept edits 項時維持現行：Shift+Tab 選定它。
#[test]
fn sa441_back_tab_item_wins_over_amending() {
    let mut menu = Menu { back_tab: Some(RULE), amend_on_back_tab: Some(0), ..menu() };
    assert_eq!(press(&mut fresh(0), &mut menu, &[BACK_TAB]).map(|chosen| chosen.item), Some(RULE));
}
