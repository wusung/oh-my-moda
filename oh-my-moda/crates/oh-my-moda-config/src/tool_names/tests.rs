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

#[test]
fn known_names() {
    for name in ["exitreeworktree", "InvalidTool", "tool", "_", ""] {
        assert!(!is_known(name), "{name}");
    }
    assert!(is_known("NotebookEdit") && !is_builtin("NotebookEdit"));
}

#[test]
fn only_a_bare_deny_of_agent_covers_the_subagent_tools() {
    for tool in ["create_subagent", "get_subagent", "list_subagents", "terminate_subagent"] {
        assert!(bare_deny_covers("Agent", tool) && bare_deny_covers("task", tool), "{tool}");
        assert!(!matches("Agent", tool) && !bare_deny_covers(tool, "Agent"), "{tool}");
    }
    assert!(!bare_deny_covers("Agent", "sendmessage"));
}
