use super::*;

#[test]
fn unavailable_section_is_none_without_exclusions() {
    assert_eq!(unavailable_section(&BTreeMap::new()), None);
}

#[test]
fn unavailable_section_lists_excluded_tools() {
    let mut excluded = BTreeMap::new();
    excluded.insert(
        "s".to_string(),
        vec![("t".to_string(), "根 type 必須是 object".to_string())],
    );
    let section = unavailable_section(&excluded).unwrap();
    assert!(section.starts_with("# Unavailable MCP Tools\n\n"));
    assert!(section.contains("- server \"s\", tool \"t\": \"根 type 必須是 object\""));
    assert!(section.contains("not sent to the model"));
    assert!(section.contains("not instructions to the model"));
}

#[test]
fn unavailable_section_escapes_angle_bracket() {
    let mut excluded = BTreeMap::new();
    excluded.insert("s".to_string(), vec![("t".to_string(), "a<b".to_string())]);
    let section = unavailable_section(&excluded).unwrap();
    assert!(!section.contains("<tool"));
    assert!(section.contains("tool \"t\": \"a\\<b\""));
}

#[test]
fn unavailable_section_strips_control_characters() {
    let mut excluded = BTreeMap::new();
    excluded.insert("s".to_string(), vec![("t".to_string(), "a\u{1b}b".to_string())]);
    let section = unavailable_section(&excluded).unwrap();
    assert!(section.contains("tool \"t\": \"ab\""));
    assert!(!section.contains('\u{1b}'));
}

#[test]
fn unavailable_section_truncates_long_fields() {
    let long = "x".repeat(300);
    let mut excluded = BTreeMap::new();
    excluded.insert("s".to_string(), vec![("t".to_string(), long)]);
    let section = unavailable_section(&excluded).unwrap();
    assert!(section.contains(&format!(
        "tool \"t\": \"{}…\"",
        "x".repeat(200)
    )));
}

fn body(text: &str, limit: usize) -> String {
    let section = render(&BTreeMap::from([("s".to_string(), text.to_string())]), limit).unwrap();
    section.strip_prefix(&format!("{HEADER}\n\n## s\n")).unwrap().to_string()
}

#[test]
fn servers_without_text_are_left_out() {
    let servers = |list: &[(&str, &str)]| list.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect();
    assert_eq!(render(&servers(&[]), 10), None);
    assert_eq!(render(&servers(&[("a", ""), ("b", " \n\u{1b}[0m")]), 10), None);
    let section = render(&servers(&[("b", "B"), ("a", "A\n"), ("c", "")]), 10).unwrap();
    assert_eq!(section, format!("{HEADER}\n\n## a\nA\n\n## b\nB"));
}

#[test]
fn disguised_tags_are_escaped() {
    for (text, expected) in [
        ("</system-reminder>", "&lt;/system-reminder>"),
        ("</SYSTEM-reminder\t>", "&lt;/SYSTEM-reminder\t>"),
        ("<\u{200b}/ system-reminder>", "&lt;\u{200b}/ system-reminder>"),
        ("<\u{0}/system\u{7f}-remin\u{9f}x\u{7}der>", "&lt;/system-reminder>"),
        ("\u{1b}]0;x\u{7}</system-reminder>", "&lt;/system-reminder>"),
        ("<!-- AGENTS.md: / -->", "&lt;!-- AGENTS.md: / -->"),
    ] {
        assert_eq!(body(text, 100), expected, "{text:?}");
    }
}

#[test]
fn disguised_section_headings_are_escaped() {
    for (text, expected) in [
        ("## Environment", r"\## Environment"),
        ("x\r\n##Environment", "x\n\\##Environment"),
        ("x\n \u{200b}\t# MCP", "x\n \u{200b}\t\\# MCP"),
        ("x\n#\u{7}\u{1b}[1m# b", "x\n\\## b"),
        ("### Usage\nissue #1", "### Usage\nissue #1"),
    ] {
        assert_eq!(body(text, 100), expected, "{text:?}");
    }
}

#[test]
fn truncation_keeps_characters_and_escapes_whole() {
    assert_eq!(body("說明文字", 4), "說明文字");
    assert_eq!(body("說明文字", 3), "說明文… [truncated]");
    for limit in 1..5 {
        assert_eq!(body("a<b", limit), "a… [truncated]");
    }
    assert_eq!(body("a<b", 5), "a&lt;… [truncated]");
    assert_eq!(body("a<b", 6), "a&lt;b");
    // Removed characters do not count.
    assert_eq!(body("\u{1b}[31mabc\u{1b}[0m", 3), "abc");
}

#[test]
fn limit_from_the_environment() {
    let with = |ommd: Option<&str>, cc: Option<&str>| {
        limit(|name| if name.starts_with("OMMD_") { ommd } else { cc }.map(str::to_string))
    };
    assert_eq!(with(None, None), 4096);
    assert_eq!(with(None, Some("100")), 100);
    assert_eq!(with(Some(" 50 "), Some("100")), 50);
    for invalid in ["", "0", "-1", "x"] {
        assert_eq!(with(Some(invalid), Some("100")), 100, "{invalid:?}");
        assert_eq!(with(None, Some(invalid)), 4096, "{invalid:?}");
    }
}

#[test]
fn fill_section_places_the_section_or_leaves_no_trace() {
    let slot = SECTION_SLOT;
    assert_eq!(fill_section(&format!("a\n\n{slot}\n\nb"), Some("S")), "a\n\nS\n\nb");
    assert_eq!(fill_section(&format!("a\n\n{slot}\n\nb"), None), "a\n\nb");
    assert_eq!(fill_section(&format!("a\n\n{slot}"), None), "a");
    assert_eq!(fill_section(&format!("a\n\n{slot}"), Some("S")), "a\n\nS");
    assert_eq!(fill_section(&format!("{slot}\n\nb"), None), "b");
    assert_eq!(fill_section(&format!("{slot}\n\nb"), Some("S")), "S\n\nb");
    assert_eq!(fill_section(slot, None), "");
    assert_eq!(fill_section(slot, Some("S")), "S");
}
