use super::*;
use oh_my_moda_ui::stdin_gate::menu::Amendable;

fn view(question: &str, options: &[&str], cursor: Option<usize>, editing: bool) -> View {
    let shown = cursor.map_or(Shown::Drafting, |i| Shown::Cursor { index: i, editing });
    View { menu: Menu { question: question.into(), options: options.iter().map(|o| o.to_string()).collect(), back_tab: None, amendable: Amendable::YesNo, rule: None, inline_text: None }, shown }
}

fn rows(view: &View, width: usize, max: usize) -> Vec<String> {
    let rows = view.rows(width, max, ColorDepth::None);
    assert!(rows.len() <= max.max(3) && rows.iter().all(|r| measure_text_width(r) < width), "{rows:?}");
    rows
}

const YES_NO: &[&str] = &["Yes", "No"];

/// FR-316-08：文字與縮排照 CC；B3 起按鍵提示為 ` tab to amend · esc to cancel`。
#[test]
fn layout_matches_claude_code() {
    let v = view("Do you want to proceed?", YES_NO, Some(0), false);
    assert_eq!(
        rows(&v, 120, 10),
        [" Do you want to proceed?", " ❯ 1. Yes", "   2. No", " tab to amend · esc to cancel"]
    );
    let v = view("Do you want to proceed?", YES_NO, None, false);
    assert_eq!(
        rows(&v, 120, 10),
        [" Do you want to proceed?", "   1. Yes", "   2. No", " Send or clear your message to answer"]
    );
    // D-300：還不能回答時沒有游標與提示，列數不變。
    let v = View { shown: Shown::Opening, ..view("Do you want to proceed?", YES_NO, Some(0), false) };
    assert_eq!(rows(&v, 120, 10), [" Do you want to proceed?", "   1. Yes", "   2. No", ""]);
}

/// 編輯中提示為 ` enter to submit · esc to cancel`。
#[test]
fn editing_shows_submit_hint() {
    let v = view("Do you want to proceed?", YES_NO, Some(0), true);
    assert_eq!(rows(&v, 120, 10)[3], " enter to submit · esc to cancel");
}

/// 附加說明顯示在同一列：` ❯ 1. Yes › 文字`。
#[test]
fn amend_text_shown_inline() {
    let mut v = view("Do you want to proceed?", YES_NO, Some(0), true);
    v.menu.inline_text = Some("also z".into());
    assert_eq!(rows(&v, 120, 10)[1], " ❯ 1. Yes › also z");
}

/// 附加說明太長時顯示結尾，前面用 `…`。
#[test]
fn amend_text_truncates_keeping_end() {
    let mut v = view("Do you want to proceed?", YES_NO, Some(0), true);
    v.menu.inline_text = Some("a-very-long-amend-text-that-exceeds-width".into());
    let rows = rows(&v, 40, 10);
    let row = &rows[1];
    assert!(row.starts_with(" ❯ 1. Yes › …"), "{row}");
    assert!(row.ends_with("ceeds-width"), "{row}");
}

/// 規則項直接顯示規則文字（未編輯時也顯示初始文字）。
#[test]
fn rule_text_shown_inline() {
    let mut v = view("Do you want to proceed?", YES_NO, Some(1), false);
    v.menu.rule = Some((1, "echo x".into()));
    assert_eq!(rows(&v, 120, 10)[1], " ❯ 1. No › echo x");
}

/// 長問題折行或縮短，仍是問題。
#[test]
fn long_question_wraps_or_shrinks_but_stays_a_question() {
    let v = view("Do you want to create a-rather-long-name.txt?", YES_NO, Some(1), false);
    assert_eq!(v.height(30), 5);
    assert_eq!(
        rows(&v, 30, 5),
        [" Do you want to create", "   a-rather-long-name.txt?", "   1. Yes", " ❯ 2. No", " tab to amend · esc to cancel"]
    );
    assert_eq!(rows(&v, 30, 4)[0], " Do you want to create…?");
    for width in 20..60 {
        for name in ["x".repeat(200), "字".repeat(90)] {
            let v = view(&format!("Do you want to make this edit to {name}?"), YES_NO, Some(0), false);
            let rows = rows(&v, width, 4);
            assert!(rows[0].starts_with(" Do you want to") && rows[0].ends_with('?'), "{rows:?}");
        }
    }
}

/// 高度不足：游標所在的選項一定看得到，其餘以 `N more lines` 表示。
#[test]
fn hidden_options_are_counted() {
    let options = ["Yes", "Yes, and A", "Yes, and B", "No"];
    let shown = |cursor, editing, max| {
        rows(&view("Do you want to proceed?", &options, Some(cursor), editing), 40, max)[1..].to_vec()
    };
    assert_eq!(shown(0, false, 6).len(), 5);
    assert_eq!(
        shown(0, false, 5),
        [" ❯ 1. Yes", "   2. Yes, and A", "   ↓ 2 more lines", " tab to amend · esc to cancel"]
    );
    assert_eq!(
        shown(2, false, 5),
        ["   ↑ 2 more lines", " ❯ 3. Yes, and B", "   ↓ 1 more lines", " tab to amend · esc to cancel"]
    );
    assert_eq!(
        shown(3, false, 5),
        ["   ↑ 2 more lines", "   3. Yes, and B", " ❯ 4. No", " tab to amend · esc to cancel"]
    );
    for cursor in 0..4 {
        for max in 3..7 {
            let rows = shown(cursor, false, max);
            assert!(rows.iter().any(|r| r.starts_with(&format!(" ❯ {}. ", cursor + 1))), "{cursor} {max}: {rows:?}");
        }
    }
}
