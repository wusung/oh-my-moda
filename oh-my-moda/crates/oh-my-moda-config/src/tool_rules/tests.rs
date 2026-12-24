use super::*;
use crate::permission_rules::{evaluate_rules, RuleDecision};

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

#[test]
fn split_respects_parentheses() {
    assert_eq!(split_tool_list("Bash(git *) Edit"), s(&["Bash(git *)", "Edit"]));
    assert_eq!(split_tool_list("Bash,Edit"), s(&["Bash", "Edit"]));
    assert_eq!(split_tool_list(" Bash(a, b) ,  Read "), s(&["Bash(a, b)", "Read"]));
}

#[test]
fn cli_lists_become_permission_rules() {
    let mut st = Settings::default();
    let w = apply_tool_rules(&mut st, &s(&["Bash,Edit"]), &s(&["Write"]));
    assert!(w.is_empty(), "{w:?}");
    assert!(st.permissions.allow.contains(&"Bash".to_string()));
    assert!(st.permissions.allow.contains(&"Edit".to_string()));
    assert!(st.permissions.deny.contains(&"Write".to_string()));
    assert_eq!(st.allowed_tools, Some(s(&["Bash", "Edit"])));
    assert_eq!(st.disallowed_tools, Some(s(&["Write"])));
    assert!(builtin_fully_denied(&st, "write"));
    assert!(!builtin_fully_denied(&st, "bash"));
}

#[test]
fn invalid_tool_warns_and_is_skipped() {
    let mut st = Settings::default();
    let w = apply_tool_rules(&mut st, &s(&["InvalidTool"]), &[]);
    assert_eq!(w.len(), 1);
    assert!(w[0].contains("InvalidTool"), "{}", w[0]);
    assert!(st.permissions.allow.is_empty());
    assert_eq!(st.allowed_tools, Some(vec![]));
}

#[test]
fn deny_takes_precedence_over_allow_pattern() {
    // Claude Code：deny 優先；裸名 deny 使整個 Bash 被拒（含 git）。
    let mut st = Settings::default();
    apply_tool_rules(&mut st, &s(&["Bash(git *)"]), &s(&["Bash"]));
    let d = evaluate_rules(&st.permissions.allow, &[], &st.permissions.deny, "Bash", Some("git status"));
    assert!(matches!(d, RuleDecision::Deny(_)));
    assert!(builtin_fully_denied(&st, "bash"));
}

#[test]
fn allow_pattern_only_matches_prefix() {
    let mut st = Settings::default();
    apply_tool_rules(&mut st, &s(&["Bash(git *)"]), &[]);
    let ok = evaluate_rules(&st.permissions.allow, &[], &st.permissions.deny, "Bash", Some("git status"));
    assert!(matches!(ok, RuleDecision::Allow(_)));
    let other = evaluate_rules(&st.permissions.allow, &[], &st.permissions.deny, "Bash", Some("ls"));
    assert_eq!(other, RuleDecision::Unmatched);
    assert!(!builtin_fully_denied(&st, "bash"));
}

#[test]
fn settings_lists_merge_with_cli_and_render() {
    let mut st = Settings::default();
    st.allowed_tools = Some(s(&["Read"]));
    apply_tool_rules(&mut st, &s(&["Edit"]), &[]);
    assert_eq!(allowed_tool_names(&st), s(&["read", "edit"]));
    let out = render_tool_rules(&st);
    assert!(out.contains("Read, Edit"), "{out}");
    assert!(out.contains("工具拒絕清單（--disallowed-tools／disallowedTools）：（未設定）"), "{out}");
}

#[test]
fn list_from_keys_accepts_string_or_array() {
    let obj: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(r#"{"allowedTools":"Bash(git *) Edit","disallowed_tools":["Write"," "]}"#).unwrap();
    assert_eq!(list_from_keys(&obj, &["allowedTools", "allowed_tools"]), Some(s(&["Bash(git *)", "Edit"])));
    assert_eq!(list_from_keys(&obj, &["disallowedTools", "disallowed_tools"]), Some(s(&["Write"])));
    assert_eq!(list_from_keys(&obj, &["nope"]), None);
}

/// `ExitWorktree` 與 `ExitWorktreeTool` 是同一個工具；錯字 `exitreeworktree` 不再是已知工具（D-249）。
#[test]
fn both_names_of_exit_worktree_work_in_every_list() {
    const TOOL: &str = "ExitWorktreeTool";
    for name in ["ExitWorktree", "ExitWorktreeTool", "exitworktree"] {
        let rule = s(&[name]);
        assert_eq!(evaluate_rules(&rule, &[], &[], TOOL, None), RuleDecision::Allow(name.into()));
        assert_eq!(evaluate_rules(&[], &rule, &[], TOOL, None), RuleDecision::Ask(name.into()));
        assert_eq!(evaluate_rules(&[], &[], &rule, TOOL, None), RuleDecision::Deny(name.into()));
        assert_eq!(evaluate_rules(&rule, &rule, &rule, "EnterWorktreeTool", None), RuleDecision::Unmatched);
        let mut st = Settings::default();
        assert!(apply_tool_rules(&mut st, &[], &rule).is_empty(), "{name}");
        assert!(builtin_fully_denied(&st, TOOL) && !builtin_fully_denied(&st, "EnterWorktreeTool"));
    }
    assert_eq!(apply_tool_rules(&mut Settings::default(), &s(&["exitreeworktree"]), &[]).len(), 1);
}
