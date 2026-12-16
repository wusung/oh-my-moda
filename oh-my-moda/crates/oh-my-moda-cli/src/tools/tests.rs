use crate::tools::parse_tools;

#[test]
fn parse_tools_empty_rejects() {
    let err = parse_tools("").unwrap_err();
    assert!(err.contains("requires at least one tool name"), "got: {err}");
}

#[test]
fn parse_tools_whitespace_only_rejects() {
    let err = parse_tools("   ,   ").unwrap_err();
    assert!(err.contains("requires at least one tool name"), "got: {err}");
}

#[test]
fn parse_tools_valid_names_accepted() {
    for t in ["read", "Read", "READ", "bash", "Bash", "write", "edit", "glob", "grep", "webfetch", "default"] {
        let got = parse_tools(t).unwrap();
        assert_eq!(got.len(), 1, "tool {t} should parse to one entry, got {got:?}");
    }
}

#[test]
fn parse_tools_comma_separated_valid() {
    let got = parse_tools("Read, Write, Edit").unwrap();
    assert_eq!(got, vec!["Read", "Write", "Edit"]);
}

#[test]
fn parse_tools_unknown_tool_rejects_and_lists_valid() {
    let err = parse_tools("bogus").unwrap_err();
    assert!(err.contains("unknown tool"), "got: {err}");
    // valid_builtin_tool_names 列出的是小寫名稱
    for name in ["read", "write", "edit", "bash", "grep", "glob", "webfetch"] {
        assert!(err.contains(name), "missing {name} in: {err}");
    }
}

#[test]
fn parse_tools_mixed_valid_and_invalid_rejects() {
    let err = parse_tools("read,bogus,write").unwrap_err();
    assert!(err.contains("unknown tool"), "got: {err}");
    assert!(err.contains("bogus"), "got: {err}");
}
