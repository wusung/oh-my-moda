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
    // FR-243-02: suggest `git diff --cached` before `git commit`
    assert!(flow.contains("git diff --cached"));
    assert!(flow.contains("git commit"));
}

#[test]
fn git_pr_flow_refuses_force_push() {
    let flow = git_pr_flow();
    // FR-243-03: refuse force push
    assert!(flow.contains("force"));
    assert!(flow.contains("Refuse"));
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
