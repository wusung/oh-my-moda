use crate::tools::{get_effective_tools_tools, parse_tools, valid_builtin_tool_names};
use oh_my_moda_config::settings::Settings;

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

#[test]
fn print_path_default_effective_tool_set_is_bash_core_plus_builtins() {
    // AC-202-07：print 路徑預設註冊集合（cli 層 get_effective_tools_tools 預設）
    // 必須等於文件化的 bash 核心＋不重疊內建工具，且每項皆可由 register_effective_tools 註冊。
    let settings = Settings::default();
    let effective = get_effective_tools_tools(None, &settings);
    let expected = [
        "bash", "create_subagent", "get_subagent", "list_subagents",
        "terminate_subagent", "agent", "memory", "mcp",
    ];
    let mut got: Vec<&str> = effective.iter().map(String::as_str).collect();
    let mut want: Vec<&str> = expected.iter().copied().collect();
    got.sort_unstable();
    want.sort_unstable();
    assert_eq!(got, want, "print 預設工具集合：{effective:?}");
    let valid: std::collections::HashSet<&str> =
        valid_builtin_tool_names().iter().copied().collect();
    for t in &effective {
        assert!(
            valid.contains(t.as_str()),
            "print 預設工具 {t} 不在 register_effective_tools 可註冊的內建名稱中"
        );
    }
}
