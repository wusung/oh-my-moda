use super::*;

#[test]
fn git_pr_flow_is_non_empty() {
    let flow = git_pr_flow();
    assert!(!flow.is_empty());
}

#[test]
fn git_pr_flow_suggests_git_status_before_add() {
    let flow = git_pr_flow();
    // FR-243-01: suggest `git status` before `git add`
    assert!(flow.contains("git status"));
    assert!(flow.contains("git add"));
}

#[test]
fn git_pr_flow_suggests_review_before_commit() {
    let flow = git_pr_flow();
    // FR-243-02: suggest `git diff HEAD` before `git commit`
    assert!(flow.contains("git diff HEAD"));
    assert!(flow.contains("git commit"));
}

#[test]
fn git_pr_flow_refuses_force_push() {
    let flow = git_pr_flow();
    // FR-243-03: refuse force push
    assert!(flow.contains("--force"));
    assert!(flow.contains("warn them about what will be overwritten first."));
}

#[test]
fn git_pr_flow_title_has_no_internal_id() {
    let flow = git_pr_flow();
    assert!(flow.starts_with("Git and pull requests:"));
    assert!(!flow.contains("(REQ-243)"));
}

#[test]
fn git_pr_flow_creates_branch_on_default_branch() {
    let flow = git_pr_flow();
    assert!(flow.contains("If you are on the default branch, create a branch first."));
}

#[test]
fn git_pr_flow_warns_before_committing_secrets() {
    let flow = git_pr_flow();
    assert!(flow.contains("Do not commit files that likely contain secrets. If the user asks for one, warn them first."));
}

#[test]
fn git_pr_flow_checks_remote_before_push() {
    let flow = git_pr_flow();
    assert!(flow.contains("Before `git push`, check the target branch and whether the remote has new commits."));
}

#[test]
fn git_pr_flow_no_interactive_flags() {
    let flow = git_pr_flow();
    assert!(flow.contains("Interactive git flags such as `git rebase -i` and `git add -i` are not supported."));
}

#[test]
fn git_pr_flow_uses_gh_and_explains_reason() {
    let flow = git_pr_flow();
    assert!(flow.contains("Use `gh` for GitHub operations. In a PR, explain the technical reason for the change."));
}

#[test]
fn git_pr_flow_confirms_branch_before_push() {
    let flow = git_pr_flow();
    // FR-243-04: confirm target branch before push
    assert!(flow.contains("target branch"));
    assert!(flow.contains("git push"));
}

#[test]
fn git_pr_flow_explains_pr_reason() {
    let flow = git_pr_flow();
    // FR-243-05: explain specific reason when suggesting a PR
    assert!(flow.contains("PR"));
    assert!(flow.contains("reason"));
}
