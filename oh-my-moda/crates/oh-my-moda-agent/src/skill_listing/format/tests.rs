use super::*;

#[test]
fn escape_removes_controls_and_keeps_one_line() {
    assert_eq!(escape("a <b>\n\n- x\t\u{1b}[0m\u{7}\u{2028}y ", usize::MAX), "a &lt;b&gt; - x [0m y");
}

#[test]
fn escape_limit_counts_characters_and_never_splits_an_entity() {
    assert_eq!(escape("字字字", 3), "字字字");
    assert_eq!(escape("字字字字", 3), "字字…");
    assert_eq!(escape("ab", 1), "…");
    assert_eq!(escape("a<", 5), "a&lt;");
    for max in 1..12 {
        let out = escape("a<b>c<d>", max);
        assert!(out.chars().count() <= max, "{max}: {out}");
        assert!(out.ends_with('…'));
        let rest = out.trim_end_matches('…').replace("&lt;", "").replace("&gt;", "");
        assert!(!rest.contains(['&', ';']), "{max}: {out}");
    }
}
