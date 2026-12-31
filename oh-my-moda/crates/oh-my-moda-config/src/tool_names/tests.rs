use super::*;

#[test]
fn ommd_and_claude_code_names_are_the_same_tool() {
    for (a, b) in [
        ("EnterWorktree", "EnterWorktreeTool"),
        ("exitworktreetool", "ExitWorktree"),
        ("enter_plan_mode", "EnterPlanMode"),
        ("ListMcpResources", "ListMcpResourcesTool"),
        ("SendMessage", "sendmessage"),
        ("Task", "Agent"),
    ] {
        assert!(matches(a, b) && matches(b, a) && is_known(a) && is_builtin(b), "{a} {b}");
    }
    for (a, b) in [("Bash", "BashOutput"), ("Read", "Write"), ("tool", "bash"), ("mcp__a__x_y", "mcp__a__xy")] {
        assert!(!matches(a, b), "{a} {b}");
    }
}

/// D-144：`*` 比對完整名稱；正式名稱或別名符合即可。
#[test]
fn globs_compare_the_whole_name() {
    for (rule, tool) in [
        ("*", "bash"),
        ("Ba*", "Bash"),
        ("*ASH", "bash"),
        ("Enter*", "EnterWorktreeTool"),
        ("*Worktree", "EnterWorktreeTool"),
        ("*WorktreeTool", "ExitWorktree"),
        ("*_subagent", "create_subagent"),
        ("*_subagent", "createsubagent"),
        ("Tas*", "Agent"),
        ("*Resources", "ListMcpResourcesTool"),
    ] {
        assert!(matches(rule, tool), "{rule} {tool}");
    }
    for (rule, tool) in
        [("Ba*", "Foo_Bash"), ("Ba*", "mcp__x__bash"), ("ash*", "bash"), ("*Tool", "bash"), ("*_read", "read"), ("mc*p", "mcp__a__b")]
    {
        assert!(!matches(rule, tool), "{rule} {tool}");
    }
    assert!(!bare_deny_covers("Agen*", "create_subagent"), "只有寫出 Agent 才涵蓋 subagent 工具");
}

#[test]
fn known_names() {
    for name in ["exitreeworktree", "InvalidTool", "tool", "_", ""] {
        assert!(!is_known(name), "{name}");
    }
    assert!(is_known("NotebookEdit") && is_builtin("NotebookEdit"));
}

#[test]
fn path_key_depends_on_tool() {
    assert_eq!(path_key("NotebookEdit"), "notebook_path");
    assert_eq!(path_key("notebookedit"), "notebook_path");
    assert_eq!(path_key("write"), "path");
    assert_eq!(path_key("edit"), "path");
    assert_eq!(path_key("READ"), "path");
    assert_eq!(path_key("bash"), "path");
}

#[test]
fn only_a_bare_deny_of_agent_covers_the_subagent_tools() {
    for tool in ["create_subagent", "get_subagent", "list_subagents", "terminate_subagent"] {
        assert!(bare_deny_covers("Agent", tool) && bare_deny_covers("task", tool), "{tool}");
        assert!(!matches("Agent", tool) && !bare_deny_covers(tool, "Agent"), "{tool}");
    }
    assert!(!bare_deny_covers("Agent", "sendmessage"));
}

/// 新增內建工具時也要加進 hook matcher 的清單，否則寫正確名稱的 hook 會收到誤報的警告（SA-346）。
#[test]
fn hook_matchers_know_every_builtin_tool() {
    const NOT_CALLED: [&str; 3] = ["fs", "mcp", "sandboxnetworkaccess"]; // 已移除，或只是規則名稱
    let missing: Vec<_> = BUILTIN
        .iter()
        .filter(|name| !NOT_CALLED.contains(name) && !crate::settings::tool_matcher::lists(&canonical(name)))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}
