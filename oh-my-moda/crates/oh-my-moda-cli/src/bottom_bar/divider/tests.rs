use super::*;

#[test]
fn matches_claude_code_layout() {
    assert_eq!(top(None, 20), "─".repeat(20));
    assert_eq!(top(Some("work"), 20), format!("{} work ─", "─".repeat(13)));
    assert_eq!(top(Some("測試名稱"), 20), format!("{} 測試名稱 ─", "─".repeat(9)));
    let long = "D-154-swe-ommd-very-long-session-name";
    assert_eq!(top(Some(long), 40), format!(" {long} ─"), "剛好 37 欄不截斷");
    assert_eq!(top(Some(&format!("{long}s")), 40), " D-154-swe-ommd-very-long-session-nam… ─");
}

#[test]
fn width_always_equals_the_terminal() {
    let names = [
        "a".to_string(),
        "D-154-swe-ommd".into(),
        "測試名稱".into(),
        "D-195 會話 name 名稱".into(),
        "x".repeat(300),
        "字".repeat(300),
        "a字".repeat(150),
        "❤️".repeat(150),
        "👩‍💻é".repeat(60),
    ];
    for width in 20..=120 {
        for name in &names {
            let row = top(Some(name), width);
            assert_eq!(measure_text_width(&row), width, "{width} 欄：{row:?}");
            assert!(row.ends_with(" ─"), "{row:?}");
            let cut = measure_text_width(name) > width - FRAME;
            assert_eq!(row.ends_with("… ─"), cut, "{width} 欄：{row:?}");
        }
    }
}

#[test]
fn control_characters_are_removed() {
    assert_eq!(top(Some("ev\x1b[2Jil\nna\r\tme"), 30), top(Some("evilname"), 30));
    for name in ["", "  ", "\x1b[2J\r\n", "\x07\t"] {
        assert_eq!(top(Some(name), 30), "─".repeat(30), "{name:?}");
    }
}
