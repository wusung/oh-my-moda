//! REQ-243: Git PR flow（git／PR 流程）。
//!
//! 引導模型在執行 git 操作時遵循安全流程：先讀取狀態、檢視變更，再
//! commit；禁止 force push；推送前建議確認目標分支與遠端變更；建立
//! PR 時說明具體理由。與 Claude Code 行為對齊（見
//! docs/requirements/sa/REQ-243-git-pr-flow.md）。此區塊會加入系統提示，
//! 適用於所有互動模式與非互動模式（--print）。

/// Return the REQ-243 git/PR flow guidance text.
///
/// Tells the model which safe steps to take around git add, commit, push and
/// PR creation, and which operations (force push) must be refused.
pub fn git_pr_flow() -> String {
    String::from(
        "Git and pull requests:\n\
        - Commit or push only when the user asks. If you are on the default branch, create a branch first.\n\
        - Before you stage or commit, run `git status`, `git diff HEAD`, and `git log --oneline -5` together in one response to review the changes. Then run `git add` and `git commit`; do not repeat the same checks unless files changed.\n\
        - Do not commit files that likely contain secrets. If the user asks for one, warn them first.\n\
        - Before `git push`, check the target branch and whether the remote has new commits.\n\
        - Do not run `git push --force` or `git push -f` on your own. If the user explicitly asks for it, warn them about what will be overwritten first.\n\
        - Interactive git flags such as `git rebase -i` and `git add -i` are not supported.\n\
        - Use `gh` for GitHub operations. In a PR, explain the technical reason for the change.\n"
    )
}

#[cfg(test)]
mod tests;
