use super::*;

fn content(input: &str) -> Content {
    Content {
        label: "❯ ".into(),
        input: input.into(),
        status: vec!["status".into()],
        mode: "mode".into(),
        ..Default::default()
    }
}

#[test]
fn six_rows_in_order() {
    let l = compose(&content("abc"), (30, 24));
    let divider = "─".repeat(30);
    assert_eq!(l.rows, ["", divider.as_str(), "❯ abc", divider.as_str(), "status", "mode"]);
    assert_eq!(l.caret, (2, 5));
}

#[test]
fn wide_text_wraps_and_caret_follows() {
    // 可用寬度 30-2-1=27：每列 13 個全形字。
    let l = compose(&content(&"字".repeat(14)), (30, 24));
    assert_eq!(l.rows.len(), 7);
    assert_eq!(l.rows[3], "  字");
    assert_eq!(l.caret, (3, 4));
}

#[test]
fn small_terminal_keeps_content_rows() {
    assert!(!fits((19, 40)) && !fits((80, 9)) && fits((20, 10)));
    let mut c = content(&"line\n".repeat(50));
    c.status = vec!["s".into(); 20];
    for rows in 10..60 {
        let l = compose(&c, (20, rows));
        assert!(l.rows.len() as u16 + MIN_CONTENT_ROWS <= rows, "{rows}: {}", l.rows.len());
        assert!(l.rows.iter().all(|r| measure_text_width(r) <= 20));
    }
}

#[test]
fn control_characters_never_reach_the_terminal() {
    let l = compose(&content("a\x1b[2Jb\tc"), (30, 24));
    assert_eq!(l.rows[2], "❯ a[2Jb c");
}

#[test]
fn caret_distance_after_reflow() {
    let l = compose(&content("abc"), (120, 40));
    assert_eq!(rows_above_caret(&l, 120), 2);
    assert_eq!(rows_above_caret(&l, 80), 3, "120 欄分隔線在 80 欄佔兩列");
    let named = Content { name: Some(format!("{}x", "字".repeat(44))), ..content("abc") };
    let l = compose(&named, (100, 40));
    assert_eq!(rows_above_caret(&l, 50), 4, "全形字跨第 50 欄，分隔線佔三列");
}

#[test]
fn name_is_only_on_the_top_divider() {
    let named = Content { name: Some("work".into()), ..content("line1\nline2") };
    let l = compose(&named, (30, 24));
    let top = format!("{} work ─", "─".repeat(23));
    assert_eq!(l.rows, ["", top.as_str(), "❯ line1", "  line2", "─".repeat(30).as_str(), "status", "mode"]);
    let plain = compose(&content("line1\nline2"), (30, 24));
    assert_eq!(l.caret, plain.caret, "名稱不影響游標位置");
}

/// 暫時區（FR-315-07）：開頭的空白列保留，文字只留最後幾列，對話區放得下全部與下方的空白列。
#[test]
fn preview_is_bounded_and_keeps_the_gap() {
    let all: Vec<String> = std::iter::once(String::new()).chain((0..90).map(|i| format!("列{i}"))).collect();
    for rows in 10..60 {
        for bar in 6..=rows - MIN_CONTENT_ROWS {
            let shown = preview(&all, (40, rows), bar as usize);
            assert_eq!((shown[0].as_str(), shown.last().unwrap().as_str()), ("", "列89"), "{rows} {bar}");
            assert!(shown.len() + 1 < (rows - bar) as usize, "{rows} {bar}: {}", shown.len());
            assert_eq!(preview(&all[1..], (40, rows), bar as usize), shown[1..], "{rows} {bar}");
        }
    }
    assert_eq!(preview(&all, (40, 30), 6).len(), 10, "不超過一半");
    assert_eq!(preview(&all, (40, 16), 6).len(), 3, "較矮的終端不超過一半");
    assert!(preview(&[], (40, 30), 6).is_empty());
}
