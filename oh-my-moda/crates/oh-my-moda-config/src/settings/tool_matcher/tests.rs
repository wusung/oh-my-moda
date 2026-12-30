use super::*;
use serde_json::{Value, json};

fn warn(hooks: Value) -> Vec<String> {
    unknown_tool_warnings(Path::new("/x/settings.json"), &serde_json::from_value(hooks).unwrap())
}

fn pre(matcher: &str) -> Vec<String> {
    warn(json!({"PreToolUse": [{"matcher": matcher, "hooks": [{"command": "x"}]}]}))
}

fn suggested(matcher: &str) -> Vec<Option<String>> {
    unknown_tools(matcher).into_iter().map(|u| u.suggestion).collect()
}

#[test]
fn a_partial_name_is_reported_with_the_file_and_the_fix() {
    let expected = "/x/settings.json: hooks.PreToolUse: matcher \"Ba\" is not a tool name and never matches; \
                    use the full tool name or a regular expression such as \"^Web\".";
    assert_eq!(pre("Ba"), [expected]);
    assert_eq!(pre("Ba|Bash, Ba"), [expected], "同一個名稱只警告一次");
}

#[test]
fn a_wrong_case_or_suffix_gets_a_suggestion() {
    assert_eq!(pre("bash").len(), 1);
    assert!(pre("bash")[0].ends_with("Did you mean \"Bash\"?"), "{:?}", pre("bash"));
    assert_eq!(suggested("BashTool"), [Some("Bash".to_string())]);
    assert_eq!(suggested("web_fetch"), [Some("WebFetch".to_string())]);
}

/// 只寫伺服器以前會涵蓋所有工具，現在完全不符合。
#[test]
fn an_mcp_server_without_a_tool_is_reported() {
    for matcher in ["mcp__github", "mcp__github__"] {
        assert_eq!(suggested(matcher), [Some("mcp__github__.*".to_string())], "{matcher}");
    }
    assert_eq!(suggested("mcp__"), [None]);
    assert!(unknown_tools("mcp__github__search|mcp__my-server__a_b").is_empty());
}

#[test]
fn valid_names_regexes_and_other_events_are_not_reported() {
    let valid = [
        "Bash", "Edit, Bash", "Write|Edit|NotebookEdit", "Write|Edit|MultiEdit", "Task", "TodoWrite", "todowrite",
        "EnterWorktree|EnterWorktreeTool", "WebSearch", "^Ba", "Ba.*", "mcp__github__.*", "*", "", " ", "Bash,",
    ];
    for matcher in valid {
        assert_eq!(pre(matcher), Vec::<String>::new(), "{matcher}");
    }
    assert!(warn(json!({"PreToolUse": [{"hooks": [{"command": "x"}]}]})).is_empty(), "省略 matcher");
    assert!(warn(json!({"PreToolUse": [{"matcher": "Ba", "hooks": []}]})).is_empty(), "沒有 hook");
    assert!(warn(json!({"Stop": [{"matcher": "Ba", "hooks": [{"command": "x"}]}]})).is_empty(), "不適用 matcher");
}

#[test]
fn claude_code_names_refer_to_the_ommd_tool() {
    for (name, tool) in [("EnterWorktree", "EnterWorktreeTool"), ("TodoWrite", "todowrite"), ("Task", "Agent")] {
        assert!(is_tool(name, tool) && is_tool(tool, tool), "{name}");
    }
    for (name, tool) in [("bash", "Bash"), ("Edit", "NotebookEdit"), ("Ba", "Bash"), ("Task", "Bash")] {
        assert!(!is_tool(name, tool), "{name}");
    }
}

#[test]
fn sa346_every_tool_event_is_checked() {
    let group = json!([{"matcher": "Ba", "hooks": [{"command": "x"}]}]);
    let got = warn(json!({"PreToolUse": group, "PostToolUse": group, "PostToolUseFailure": group, "Stop": group}));
    let events: Vec<_> = got.iter().map(|line| line.split(": ").nth(1).unwrap()).collect();
    assert_eq!(events, ["hooks.PostToolUse", "hooks.PostToolUseFailure", "hooks.PreToolUse"], "{got:?}");
}
