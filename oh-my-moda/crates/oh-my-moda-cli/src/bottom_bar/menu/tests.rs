use super::*;

fn view(question: &str, options: &[&str], cursor: Option<usize>) -> View {
    let shown = cursor.map_or(Shown::Drafting, Shown::Cursor);
    View { menu: Menu { question: question.into(), options: options.iter().map(|o| o.to_string()).collect(), back_tab: None }, shown }
}

fn rows(view: &View, width: usize, max: usize) -> Vec<String> {
    let rows = view.rows(width, max, ColorDepth::None);
    assert!(rows.len() <= max.max(3) && rows.iter().all(|r| measure_text_width(r) < width), "{rows:?}");
    rows
}

const YES_NO: &[&str] = &["Yes", "No"];

/// FR-316-08：文字與縮排照 CC。
#[test]
fn layout_matches_claude_code() {
    let v = view("Do you want to proceed?", YES_NO, Some(0));
    assert_eq!(rows(&v, 120, 10), [" Do you want to proceed?", " ❯ 1. Yes", "   2. No", " esc to cancel"]);
    let v = view("Do you want to proceed?", YES_NO, None);
    assert_eq!(
        rows(&v, 120, 10),
        [" Do you want to proceed?", "   1. Yes", "   2. No", " Send or clear your message to answer"]
    );
    // D-300：還不能回答時沒有游標與提示，列數不變。
    let v = View { shown: Shown::Opening, ..v };
    assert_eq!(rows(&v, 120, 10), [" Do you want to proceed?", "   1. Yes", "   2. No", ""]);
}

#[test]
fn long_question_wraps_or_shrinks_but_stays_a_question() {
    let v = view("Do you want to create a-rather-long-name.txt?", YES_NO, Some(1));
    assert_eq!(v.height(30), 5);
    assert_eq!(
        rows(&v, 30, 5),
        [" Do you want to create", "   a-rather-long-name.txt?", "   1. Yes", " ❯ 2. No", " esc to cancel"]
    );
    assert_eq!(rows(&v, 30, 4)[0], " Do you want to create…?");
    for width in 20..60 {
        for name in ["x".repeat(200), "字".repeat(90)] {
            let v = view(&format!("Do you want to make this edit to {name}?"), YES_NO, Some(0));
            let rows = rows(&v, width, 4);
            assert!(rows[0].starts_with(" Do you want to") && rows[0].ends_with('?'), "{rows:?}");
        }
    }
}

/// 高度不足：游標所在的選項一定看得到，其餘以 `N more lines` 表示。
#[test]
fn hidden_options_are_counted() {
    let options = ["Yes", "Yes, and A", "Yes, and B", "No"];
    let shown = |cursor, max| rows(&view("Do you want to proceed?", &options, Some(cursor)), 40, max)[1..].to_vec();
    assert_eq!(shown(0, 6).len(), 5);
    assert_eq!(shown(0, 5), [" ❯ 1. Yes", "   2. Yes, and A", "   ↓ 2 more lines", " esc to cancel"]);
    assert_eq!(shown(2, 5), ["   ↑ 2 more lines", " ❯ 3. Yes, and B", "   ↓ 1 more lines", " esc to cancel"]);
    assert_eq!(shown(3, 5), ["   ↑ 2 more lines", "   3. Yes, and B", " ❯ 4. No", " esc to cancel"]);
    for cursor in 0..4 {
        for max in 3..7 {
            let rows = shown(cursor, max);
            assert!(rows.iter().any(|r| r.starts_with(&format!(" ❯ {}. ", cursor + 1))), "{cursor} {max}: {rows:?}");
        }
    }
}
