use super::*;

#[test]
fn tool_usage_policy_is_non_empty() {
    let policy = tool_usage_policy();
    assert!(!policy.is_empty());
}

#[test]
fn tool_usage_policy_prefers_dedicated_tools_over_bash() {
    let policy = tool_usage_policy();
    // FR-240-01: read a file -> read tool, not bash cat
    assert!(policy.contains("read"));
    assert!(policy.contains("cat"));
    // FR-240-02: search file contents -> grep tool, not bash grep
    assert!(policy.contains("grep"));
    // FR-240-03: list files by name/pattern -> glob tool, not bash find
    assert!(policy.contains("glob"));
    assert!(policy.contains("find"));
    // FR-240-04: modify a file -> edit tool, not bash sed -i
    assert!(policy.contains("edit"));
    // FR-240-05: create/overwrite a file -> write tool, not bash redirection
    assert!(policy.contains("write"));
    // FR-240-06: fetch a URL -> webfetch tool, not bash curl
    assert!(policy.contains("webfetch"));
    assert!(policy.contains("curl"));
}

#[test]
fn tool_usage_policy_allows_bash_for_build_test_git_package() {
    let policy = tool_usage_policy();
    // FR-240-07: build, test, git, package management may use bash
    assert!(policy.to_ascii_lowercase().contains("build"));
    assert!(policy.contains("test"));
    assert!(policy.contains("git"));
    assert!(policy.contains("package"));
    assert!(policy.contains("bash"));
}

#[test]
fn tool_usage_policy_sends_independent_calls_together() {
    let policy = tool_usage_policy();
    // P-04: independent calls go in one response
    assert!(policy.contains(
        "Send tool calls that do not depend on each other together in one response: file reads, searches, and git queries such as status, diff, and log. Wait for a result only when a later call needs it."
    ));
}

#[test]
fn tool_usage_policy_denied_call_is_not_repeated() {
    let policy = tool_usage_policy();
    // P-18
    assert!(policy.contains(
        "If a tool call is denied, do not repeat the same call. Change your approach, or explain what you need."
    ));
}

#[test]
fn tool_usage_policy_hook_output_is_feedback() {
    let policy = tool_usage_policy();
    // P-22
    assert!(policy.contains("Treat output from hooks as feedback from the user."));
}

#[test]
fn tool_usage_policy_title_has_no_internal_id() {
    let policy = tool_usage_policy();
    assert!(policy.starts_with("Tool usage policy:"));
    assert!(!policy.contains("(REQ-240)"));
}

#[test]
fn sections_subagent_is_just_policy() {
    assert_eq!(sections(true), tool_usage_policy());
    assert!(!sections(true).contains("Conversation:"));
}

#[test]
fn sections_main_session_includes_conversation() {
    let sections = sections(false);
    assert!(
        sections.contains("\n\nConversation:\n- Text you write outside tool calls is shown to the user and rendered as Markdown.")
    );
    assert!(!sections.contains("\n\n\n"), "不應出現兩個連續空行：{sections}");
}

#[test]
fn main_session_notes_without_auto_compact() {
    let notes = main_session_notes(false);
    assert!(notes.contains("Conversation:"));
    assert!(!notes.contains("summarized automatically"));
}

#[test]
fn main_session_notes_with_auto_compact() {
    let notes = main_session_notes(true);
    assert!(notes.contains("summarized automatically"));
    assert!(notes.contains("Do not stop early for that reason."));
}
