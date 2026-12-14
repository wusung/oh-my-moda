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
