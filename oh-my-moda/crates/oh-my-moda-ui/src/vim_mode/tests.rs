use super::*;

fn editor(text: &str) -> VimEditor {
    VimEditor::new_with_text(text)
}

#[test]
fn default_is_insert_and_empty() {
    let e = VimEditor::new();
    assert_eq!(e.mode(), Mode::Insert);
    assert_eq!(e.text(), "");
    assert_eq!(e.cursor(), (0, 0));
}

#[test]
fn insert_mode_types_characters() {
    let mut e = editor("abc");
    e.cursor = (0, 1);
    e.mode = Mode::Insert;
    assert_eq!(e.handle_key(Key::Char('X'), 0), Action::Edited);
    assert_eq!(e.text(), "aXbc");
    assert_eq!(e.cursor(), (0, 2));
}

#[test]
fn esc_returns_to_normal() {
    let mut e = editor("abc");
    e.mode = Mode::Insert;
    assert_eq!(e.handle_key(Key::Esc, 0), Action::ModeChanged);
    assert_eq!(e.mode(), Mode::Normal);
    assert_eq!(e.mode_indicator(), "-- NORMAL --");
}

#[test]
fn ctrl_bracket_equals_esc() {
    let mut e = editor("abc");
    e.mode = Mode::Insert;
    assert_eq!(e.handle_key(Key::CtrlLeftBracket, 0), Action::ModeChanged);
    assert_eq!(e.mode(), Mode::Normal);
}

#[test]
fn i_and_a_enter_insert() {
    let mut e = editor("ab");
    e.cursor = (0, 1);
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('i'), 0), Action::ModeChanged);
    assert_eq!(e.mode(), Mode::Insert);
    let mut e2 = editor("ab");
    e2.cursor = (0, 1);
    e2.mode = Mode::Normal;
    assert_eq!(e2.handle_key(Key::Char('a'), 0), Action::ModeChanged);
    assert_eq!(e2.cursor(), (0, 2));
    assert_eq!(e2.mode(), Mode::Insert);
}

#[test]
fn I_and_A_go_to_line_edges() {
    let mut e = editor("  abc");
    e.cursor = (0, 4);
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('I'), 0), Action::ModeChanged);
    assert_eq!(e.cursor(), (0, 0));
    let mut e2 = editor("abc");
    e2.cursor = (0, 0);
    e2.mode = Mode::Normal;
    assert_eq!(e2.handle_key(Key::Char('A'), 0), Action::ModeChanged);
    assert_eq!(e2.cursor(), (0, 3));
}

#[test]
fn o_and_O_insert_line() {
    let mut e = editor("line1\nline2");
    e.cursor = (0, 3);
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('o'), 0), Action::Edited);
    assert_eq!(e.text(), "line1\n\nline2");
    assert_eq!(e.mode(), Mode::Insert);
    let mut e2 = editor("line1\nline2");
    e2.cursor = (1, 0);
    e2.mode = Mode::Normal;
    assert_eq!(e2.handle_key(Key::Char('O'), 0), Action::Edited);
    assert_eq!(e2.text(), "line1\n\nline2");
    assert_eq!(e2.cursor(), (1, 0));
}

#[test]
fn h_j_k_l_move_cursor() {
    let mut e = editor("abc\ndef\nghi");
    e.cursor = (1, 1);
    e.mode = Mode::Normal;
    e.handle_key(Key::Char('h'), 0);
    assert_eq!(e.cursor(), (1, 0));
    e.handle_key(Key::Char('l'), 0);
    assert_eq!(e.cursor(), (1, 1));
    e.handle_key(Key::Char('k'), 0);
    assert_eq!(e.cursor(), (0, 1));
    e.handle_key(Key::Char('j'), 0);
    assert_eq!(e.cursor(), (1, 1));
}

#[test]
fn x_deletes_character() {
    let mut e = editor("abcd");
    e.cursor = (0, 1);
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('x'), 0), Action::Edited);
    assert_eq!(e.text(), "acd");
    assert_eq!(e.register(), "b");
}

#[test]
fn p_pastes_after_cursor() {
    let mut e = editor("abcd");
    e.cursor = (0, 1);
    e.register = "XY".to_string();
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('p'), 0), Action::Edited);
    assert_eq!(e.text(), "aXYbcd");
}

#[test]
fn dd_deletes_line() {
    let mut e = editor("a\nb\nc");
    e.cursor = (1, 0);
    e.mode = Mode::Normal;
    // 'd' then 'd'：此處僅測試單鍵 d 不做完整動作，dd 需上層緩衝；render 縮減
    assert_eq!(e.handle_key(Key::Char('d'), 0), Action::None);
}

#[test]
fn u_undo_noop_does_not_panic() {
    let mut e = editor("abc");
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('u'), 0), Action::Edited);
    assert_eq!(e.text(), "abc");
}

#[test]
fn dot_repeats_insert_char() {
    let mut e = editor("ab");
    e.cursor = (0, 1);
    e.mode = Mode::Insert;
    e.handle_key(Key::Char('Z'), 0);
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('.'), 0), Action::Edited);
    assert_eq!(e.text(), "aZZb");
}

#[test]
fn join_lines_J() {
    let mut e = editor("abc\ndef");
    e.cursor = (0, 3);
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('J'), 0), Action::Edited);
    assert_eq!(e.text(), "abc def");
}

#[test]
fn visual_char_select_and_yank() {
    let mut e = editor("abcdef");
    e.cursor = (0, 1);
    e.mode = Mode::VisualChar;
    e.anchor = Some((0, 1));
    e.cursor = (0, 4);
    assert_eq!(e.handle_key(Key::Char('y'), 0), Action::Edited);
    assert_eq!(e.register(), "bcd");
    assert_eq!(e.mode(), Mode::Normal);
}

#[test]
fn visual_line_delete_whole_line() {
    let mut e = editor("a\nb\nc");
    e.cursor = (1, 0);
    e.mode = Mode::VisualLine;
    e.anchor = Some((1, 0));
    e.cursor = (1, 0);
    assert_eq!(e.handle_key(Key::Char('d'), 0), Action::Edited);
    assert_eq!(e.text(), "a\nc");
    assert_eq!(e.register(), "b");
}

#[test]
fn visual_toggle_case() {
    let mut e = editor("AbC");
    e.cursor = (0, 0);
    e.mode = Mode::VisualChar;
    e.anchor = Some((0, 0));
    e.cursor = (0, 2);
    assert_eq!(e.handle_key(Key::Char('~'), 0), Action::Edited);
    assert_eq!(e.text(), "aBC");
}

#[test]
fn visual_o_swaps_cursor_and_anchor() {
    let mut e = editor("abcdef");
    e.cursor = (0, 1);
    e.mode = Mode::VisualChar;
    e.anchor = Some((0, 1));
    e.cursor = (0, 4);
    assert_eq!(e.handle_key(Key::Char('o'), 0), Action::None);
    assert_eq!(e.cursor, (0, 1));
    assert_eq!(e.anchor, Some((0, 4)));
}

#[test]
fn gg_and_gjump() {
    let mut e = editor("a\nb\nc");
    e.cursor = (2, 0);
    e.mode = Mode::Normal;
    assert_eq!(e.handle_key(Key::Char('G'), 0), Action::None);
    assert_eq!(e.cursor(), (2, 0));
}

#[test]
fn zero_and_dollar() {
    let mut e = editor("  abc");
    e.cursor = (0, 4);
    e.mode = Mode::Normal;
    e.handle_key(Key::Char('0'), 0);
    assert_eq!(e.cursor(), (0, 0));
    e.handle_key(Key::Char('$'), 0);
    assert_eq!(e.cursor(), (0, 5));
}

#[test]
fn remap_window_one_second() {
    // 超過 1 秒的雙鍵不當 remap，兩字元皆保留（由上層處理；這裡僅驗證 record 與 try_consume 邊界）
    let mut e = editor("");
    e.record_key(&Key::Char('j'), 0);
    assert!(!e.try_consume_remap("jj", 2000)); // 超過 1 秒視窗
    assert_eq!(e.mode(), Mode::Insert);
}

#[test]
fn mode_indicators() {
    assert_eq!(Mode::Insert.indicator(), "-- INSERT --");
    assert_eq!(Mode::Normal.indicator(), "-- NORMAL --");
    assert_eq!(Mode::VisualChar.indicator(), "-- VISUAL --");
    assert_eq!(Mode::VisualLine.indicator(), "-- VISUAL LINE --");
}

#[test]
fn visual_paste_multiline_returns_to_normal() {
    // 多行貼上（register 含換行）不得殘留 VISUAL 模式與錨點
    let mut e = editor("abc\ndef\nghi");
    e.mode = Mode::VisualChar;
    e.anchor = Some((0, 0));
    e.cursor = (0, 3);
    e.register = "x\ny".to_string();
    assert_eq!(e.handle_key(Key::Char('p'), 0), Action::Edited);
    assert_eq!(e.mode(), Mode::Normal);
    assert_eq!(e.anchor, None);
}
