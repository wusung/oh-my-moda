use super::*;

fn content(input: &str) -> Content {
    Content {
        label: "❯ ".into(),
        input: Shown { text: input.into(), caret: input.len() },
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

/// U8：31 列輸入在 24 列的終端：游標在頭、中、尾都看得到，輸入列不超過 7 列。
#[test]
fn long_input_scrolls_to_the_caret() {
    let text: Vec<String> = (1..=31).map(|i| format!("列{i:02}")).collect();
    let text = text.join("\n");
    let at = |line: &str| text.find(line).unwrap();
    for (caret, line, first) in [(0, "列01", "列01"), (at("列16"), "列16", "列13"), (text.len(), "列31", "列25")] {
        let mut c = content("");
        c.input = Shown { text: text.clone(), caret };
        let l = compose(&c, (80, 24));
        assert_eq!(l.rows.len(), 1 + 1 + 7 + 1 + 2, "{line}: {:?}", l.rows);
        assert_eq!(l.rows[2], format!("❯ {first}"));
        assert!(l.rows[l.caret.0 as usize].ends_with(line), "{line}: {:?}", l.rows);
    }
    assert_eq!((input_limit(10), input_limit(16), input_limit(24), input_limit(60)), (3, 3, 7, 25));
}

/// 自畫游標反白游標處的字；在空白處折行。
#[test]
fn drawn_caret_covers_the_character_under_it() {
    let row = |text: &str, caret| {
        let mut c = content("");
        c.draw_caret = true;
        c.input = Shown { text: text.into(), caret };
        compose(&c, (30, 24))
    };
    assert_eq!(row("a字b", 1).rows[2], "❯ a\x1b[7m字\x1b[27mb");
    assert_eq!(row("abc", 3).rows[2], "❯ abc\x1b[7m \x1b[0m");
    let words = "aaaa bbbb cccc dddd eeee ffff gggg";
    let l = row(words, words.len());
    assert_eq!((l.rows[2].as_str(), l.caret), ("❯ aaaa bbbb cccc dddd eeee ", (3, 11)));
    let l = row(words, 0);
    assert_eq!((l.rows[2].as_str(), l.caret), ("❯ \x1b[7ma\x1b[27maaa bbbb cccc dddd eeee ", (2, 2)));
}
