use super::applies;

/// AC-309-01 的比對表。
#[test]
fn tool_names_match_in_full_and_other_forms_are_regexes() {
    for matcher in ["Bash", "^Ba", "Edit, Bash", "Edit|Bash", "Bash,", "*", "", "  ", "B.sh", "ash$"] {
        assert!(applies("PreToolUse", matcher, "Bash"), "{matcher}");
    }
    for matcher in ["Ba", "Edit|Write", "bash", "Edit Bash", "|", "^Bash2$", "["] {
        assert!(!applies("PreToolUse", matcher, "Bash"), "{matcher}");
    }
}

#[test]
fn similar_tools_need_their_own_name() {
    assert!(!applies("PreToolUse", "Edit", "NotebookEdit"));
    assert!(applies("PreToolUse", "Write|Edit|NotebookEdit", "NotebookEdit"));
    assert!(!applies("PreToolUse", "mcp__gh", "mcp__gh__search"));
    for matcher in ["mcp__gh__search", "mcp__gh__.*"] {
        assert!(applies("PreToolUse", matcher, "mcp__gh__search"), "{matcher}");
    }
}

#[test]
fn claude_code_tool_names_match_the_ommd_tool() {
    for (matcher, tool) in [("EnterWorktree", "EnterWorktreeTool"), ("Bash|TodoWrite", "todowrite"), ("Task", "Agent")] {
        assert!(applies("PreToolUse", matcher, tool), "{matcher}");
        assert!(applies("PreToolUse", tool, tool), "{tool}");
    }
}

/// SA-346：`SubagentStop` 比對子代理類型（完全相符、區分大小寫；`""`／`*` 全符合；其他為正規表示式）。
#[test]
fn subagent_stop_matches_agent_type() {
    for matcher in ["", "*", "zt", "z.*", "^zt$", "t$"] {
        assert!(applies("SubagentStop", matcher, "zt"), "{matcher}");
    }
    for matcher in ["other", "ZT", "Zt", "t", "^t", "["] {
        assert!(!applies("SubagentStop", matcher, "zt"), "{matcher}");
    }
    // 主會話沒有代理類型：空目標只在空字串與 `*` 時相符
    assert!(applies("SubagentStop", "", "") && applies("SubagentStop", "*", ""));
    assert!(!applies("SubagentStop", "zt", ""));
}

/// AC-109-07：`Interrupt` 比對中斷來源；工具別名不適用。
#[test]
fn interrupt_matches_the_source_and_stop_ignores_the_matcher() {
    for matcher in ["user", "user|system", "user, system", "^us", "*", ""] {
        assert!(applies("Interrupt", matcher, "user"), "{matcher}");
    }
    for matcher in ["us", "User", "session", "person", "["] {
        assert!(!applies("Interrupt", matcher, "user"), "{matcher}");
    }
    assert!(!applies("Interrupt", "Task", "Agent"));
    assert!(applies("Stop", "Ba", ""));
}

#[test]
fn sa346_events_after_a_tool_use_the_same_rules() {
    for event in ["PostToolUse", "PostToolUseFailure"] {
        assert!(applies(event, "Edit|Bash", "Bash") && applies(event, "^Ba", "Bash"), "{event}");
        assert!(!applies(event, "Ba", "Bash") && !applies(event, "Edit", "Bash"), "{event}");
    }
}
