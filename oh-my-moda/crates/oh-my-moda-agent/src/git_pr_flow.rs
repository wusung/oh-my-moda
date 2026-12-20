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
        "Git/PR flow (REQ-243):\n\
        - Before running `git add` or similar staging, first suggest running \
          `git status` to review the current state.\n\
        - Before running `git commit`, first suggest reviewing the changes to \
          be committed (e.g. via `git diff --cached`).\n\
        - Refuse to run `git push --force` or `git push -f`; do not perform \
          unsafe force pushes.\n\
        - Before running `git push`, first suggest confirming the target \
          branch and reviewing remote changes.\n\
        - When suggesting to create a PR, explain the specific technical \
          reason for the change.\n\
        - `git diff --staged` is read-only and may be run freely.\n"
    )
}

#[cfg(test)]
mod tests;
