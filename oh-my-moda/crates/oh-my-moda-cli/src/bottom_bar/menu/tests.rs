use super::*;

fn view(question: &str, options: &[&str], cursor: Option<usize>) -> View {
    let shown = cursor.map_or(Shown::Drafting, |index| Shown::Cursor { index, editing: None });
    View { menu: Menu { question: question.into(), options: options.iter().map(|o| o.to_string()).collect(), ..Menu::default() }, shown }
}

/// 游標在結尾時的反白空白；以下斷言比對不含它的文字，游標另由 `caret_is_reversed` 檢查。
const END_CARET: &str = "\x1b[7m \x1b[27m";

fn rows(view: &View, width: usize, max: usize) -> Vec<String> {
    let rows: Vec<String> = view.rows(width, max, ColorDepth::None).iter().map(|row| row.replace(END_CARET, "")).collect();
    assert!(rows.len() <= max.max(3) && rows.iter().all(|r| measure_text_width(r) < width), "{rows:?}");
    rows
}

const YES_NO: &[&str] = &["Yes", "No"];

/// FR-316-08：文字與縮排照 CC。
#[test]
fn layout_matches_claude_code() {
    let v = view("Do you want to proceed?", YES_NO, Some(0));
    assert_eq!(rows(&v, 120, 10), [" Do you want to proceed?", " ❯ 1. Yes", "   2. No", " tab to amend · esc to cancel"]);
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
        [" Do you want to create", "   a-rather-long-name.txt?", "   1. Yes", " ❯ 2. No", " tab to amend · esc to cancel"]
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
    assert_eq!(shown(0, 5), [" ❯ 1. Yes", "   2. Yes, and A", "   ↓ 2 more lines", " tab to amend · esc to cancel"]);
    assert_eq!(shown(2, 5), ["   ↑ 2 more lines", " ❯ 3. Yes, and B", "   ↓ 1 more lines", " tab to amend · esc to cancel"]);
    assert_eq!(shown(3, 5), ["   ↑ 2 more lines", "   3. Yes, and B", " ❯ 4. No", " tab to amend · esc to cancel"]);
    for cursor in 0..4 {
        for max in 3..7 {
            let rows = shown(cursor, max);
            assert!(rows.iter().any(|r| r.starts_with(&format!(" ❯ {}. ", cursor + 1))), "{cursor} {max}: {rows:?}");
        }
    }
}

/// `Yes`（可附加說明）與規則；游標在第 `index` 項，正在輸入。
fn editing(index: usize, amend: &str, rule: &str) -> View {
    let prefix = "Yes, and don't ask again for: ";
    let mut v = view("Do you want to proceed?", &["Yes", "Yes, and don't ask again for: x *", "No"], Some(index));
    v.menu.inputs = vec![Input::Amend(amend.into()), Input::Rule { prefix: prefix.into(), text: rule.into() }];
    let text = if index == 0 { amend } else { rule };
    v.shown = Shown::Cursor { index, editing: Some(text.len()) };
    v
}

/// FR-316-21、22：說明接在選項後面，規則在選項文字內；其他項目的文字保留在畫面上。
#[test]
fn typed_text_is_shown_in_the_option() {
    assert_eq!(
        rows(&editing(0, "also\nz", "x"), 120, 10),
        [
            " Do you want to proceed?",
            " ❯ 1. Yes › also z",
            "   2. Yes, and don't ask again for: x",
            "   3. No",
            " enter to submit · esc to cancel"
        ]
    );
    let shown = rows(&editing(1, "", "x *y"), 120, 10);
    assert_eq!((shown[1].as_str(), shown[2].as_str()), ("   1. Yes", " ❯ 2. Yes, and don't ask again for: x *y"));
    assert_eq!(rows(&editing(0, "", "x"), 120, 10)[1], " ❯ 1. Yes › ");
}

/// 剛好放得下時一字不少；少一欄才縮短。
#[test]
fn text_that_just_fits_is_not_shortened() {
    let row = " ❯ 2. Yes, and don't ask again for: x *y";
    let width = measure_text_width(row) + 1;
    assert_eq!(rows(&editing(1, "", "x *y"), width, 10)[2], row);
    assert!(rows(&editing(1, "", "x *y"), width - 1, 10)[2].contains('…'));
    let label = "   2. No, and tell it why";
    let v = view("Do you want to proceed?", &["Yes", "No, and tell it why"], Some(0));
    let width = measure_text_width(label) + 1;
    assert_eq!(rows(&v, width, 10).iter().filter(|r| *r == label).count(), 1);
    assert!(!rows(&v, width - 1, 10).iter().any(|r| r == label));
}

/// 太長時看得到正在打的結尾，選項編號一定在。
#[test]
fn long_text_keeps_its_end() {
    for text in ["a-rather-long-text-".repeat(5) + "end", "很長的說明".repeat(20) + "end"] {
        for width in 20..70 {
            for (index, mark) in [(0, " ❯ 1. "), (1, " ❯ 2. ")] {
                let shown = rows(&editing(index, &text, &text), width, 10);
                let row = shown.iter().find(|row| row.contains('❯')).unwrap();
                assert!(row.starts_with(mark) && row.ends_with("end") && row.contains('…'), "{width}: {row}");
            }
        }
    }
}

/// 規則無效的原因在問題與選項之間；放不下時先省略，問題、游標所在選項與提示仍在。
#[test]
fn notice_gives_way_first() {
    let mut v = editing(1, "", "(");
    v.menu.notice = Some("bad rule".into());
    assert_eq!(v.height(120), 6);
    assert_eq!(rows(&v, 120, 6)[1], " bad rule");
    for max in 3..6 {
        let rows = rows(&v, 120, max);
        assert!(!rows.iter().any(|r| r.contains("bad rule")), "{max}: {rows:?}");
        assert!(rows[0].contains("proceed?") && rows.iter().any(|r| r.starts_with(" ❯ 2. ")), "{max}: {rows:?}");
        assert_eq!(rows.last().unwrap(), " enter to submit · esc to cancel");
    }
}

/// REQ-335：游標處反白；太長時不論游標在頭、中、尾都看得到，且不超出終端寬度。
#[test]
fn caret_is_reversed() {
    let row = |amend: &str, caret: usize, width| {
        let mut v = editing(0, amend, "x");
        v.shown = Shown::Cursor { index: 0, editing: Some(caret) };
        // 窄的終端上問題會折成兩列，選項列的位置不固定。
        v.rows(width, 10, ColorDepth::None).into_iter().find(|row| row.contains('❯')).unwrap()
    };
    assert_eq!(row("abc", 1, 40), " ❯ 1. Yes › a\x1b[7mb\x1b[27mc");
    assert_eq!(row("abc", 3, 40), format!(" ❯ 1. Yes › abc{END_CARET}"));
    assert_eq!(row("a\nb", 1, 40), " ❯ 1. Yes › a\x1b[7m \x1b[27mb");
    for text in ["abcdefghij".repeat(10), "很長的說明".repeat(20)] {
        for caret in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
            for width in [20, 33, 48] {
                let shown = row(&text, caret, width);
                let under = text[caret..].chars().next().unwrap_or(' ');
                assert!(shown.contains(&format!("\x1b[7m{under}\x1b[27m")), "{width} {caret}: {shown}");
                assert!(measure_text_width(&shown) <= width, "{width} {caret}: {shown}");
            }
        }
    }
}
