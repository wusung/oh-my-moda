use super::escape_literal_braces;

#[test]
fn escape_literal_braces_unescaped_brace_becomes_literal() {
    assert_eq!(escape_literal_braces("Ultrareview {"), r#"Ultrareview \{"#);
}

#[test]
fn escape_literal_braces_stray_closing_brace_escaped() {
    assert_eq!(escape_literal_braces("end}"), r#"end\}"#);
}

#[test]
fn escape_literal_braces_valid_counted_repetition_unchanged() {
    assert_eq!(escape_literal_braces("a{3}"), "a{3}");
    assert_eq!(escape_literal_braces("a{3,}"), "a{3,}");
    assert_eq!(escape_literal_braces("a{3,5}"), "a{3,5}");
}

#[test]
fn escape_literal_braces_invalid_brace_construct_escaped() {
    assert_eq!(escape_literal_braces("a{3"), r#"a\{3"#);
    assert_eq!(escape_literal_braces("{3, 5}"), r#"\{3, 5\}"#);
    assert_eq!(escape_literal_braces(""), "");
    assert_eq!(escape_literal_braces("no braces"), "no braces");
}

#[test]
fn escape_literal_braces_escaped_pattern_compiles_as_regex() {
    use regex::Regex;

    let escaped = escape_literal_braces("Ultrareview {");
    assert!(Regex::new(&escaped).is_ok(), "逃逸後的 pattern 必須可編譯：{escaped}");
    let re = Regex::new(&escaped).unwrap();
    assert!(re.is_match("Ultrareview {"));
    assert!(!re.is_match("Ultrareview"));
}