//! 移除 worktree 會遺失什麼（REQ-189 FR-189-26，D-249）。只讀取，不改變任何內容。
//!
//! 核准畫面、拒絕訊息與移除前的重新檢查都用同一份結果。

use super::repo::head_commit;
use super::state::WorktreeState;
use crate::repo_git;
use crate::tool::bash::{running_in, Task};
use crate::tool::Loss;
use std::path::Path;

/// 被忽略的檔案不算。
#[derive(Default)]
pub struct Changes {
    /// `git status` 的各列：已修改與未追蹤的檔案。
    files: Vec<String>,
    /// 原分支沒有的 commit 數。
    commits: usize,
    head: Option<String>,
    /// 在 worktree 內啟動、還在執行的背景命令。
    tasks: Vec<Task>,
    /// 無法判斷的原因；視為有變更。
    unknown: Vec<String>,
}

impl Changes {
    /// 檢查 `state` 的 worktree；`main` 是主工作樹。
    pub fn inspect(state: &WorktreeState, main: &Path) -> Self {
        let worktree = &state.worktree;
        let mut changes = Self { head: head_commit(worktree), tasks: running_in(worktree), ..Self::default() };
        // 使用者的 `status.showUntrackedFiles` 可能隱藏未追蹤的檔案，因此明確指定。
        match git(worktree, &["status", "--porcelain", "--untracked-files=all"]) {
            Ok(out) => changes.files = out.lines().map(String::from).collect(),
            Err(e) => changes.unknown.push(e),
        }
        match new_commits(state, main, changes.head.as_deref()) {
            Ok(count) => changes.commits = count,
            Err(e) => changes.unknown.push(e),
        }
        // submodule 的庫放在 worktree 的 git 目錄內，未推送的 commit 會一起消失。
        match has_submodules(worktree) {
            Ok(false) => {}
            Ok(true) => changes.unknown.push("it contains submodules, which may have unpushed commits".into()),
            Err(e) => changes.unknown.push(e),
        }
        changes
    }

    /// 檢查時 HEAD 指向的 commit。
    pub fn head(&self) -> Option<&str> {
        self.head.as_deref()
    }

    /// 移除會造成的損失；沒有變更時為 `None`。
    pub fn loss(&self) -> Option<Loss> {
        let mut parts = Vec::new();
        if !self.files.is_empty() {
            parts.push(count(self.files.len(), "uncommitted file"));
        }
        if self.commits > 0 {
            parts.push(format!("{} not on the original branch", count(self.commits, "commit")));
        }
        if !self.tasks.is_empty() {
            let shown: Vec<String> = self.tasks.iter().map(|task| format!("`{}`", task.shown())).collect();
            parts.push(format!("{} still running ({})", count(self.tasks.len(), "background task"), shown.join(", ")));
        }
        if !self.unknown.is_empty() {
            parts.push(format!("possible changes that could not be checked ({})", self.unknown.join("; ")));
        }
        if parts.is_empty() {
            return None;
        }
        let text = format!("The worktree has {}. Removing it will discard this work permanently.", parts.join(", "));
        let detail = format!("{:?}", (&self.files, self.commits, &self.head, &self.tasks, &self.unknown));
        Some(Loss { text, detail, always_ask: false })
    }
}

fn count(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// `head`（worktree 的 HEAD）有、而建立時的基礎與原目錄的 HEAD 都沒有的 commit 數。
fn new_commits(state: &WorktreeState, main: &Path, head: Option<&str>) -> Result<usize, String> {
    let head = head.ok_or("the current commit could not be read")?;
    let original = head_commit(&state.original_dir).or_else(|| head_commit(main));
    // 狀態檔的值會放進 git 的參數，只接受 commit hash。
    let base = state.base.clone().filter(|base| !base.is_empty() && base.bytes().all(|b| b.is_ascii_hexdigit()));
    let known: Vec<String> = original.into_iter().chain(base).collect();
    if known.is_empty() {
        return Err("the original branch could not be found".into());
    }
    let mut args = vec!["rev-list", "--count", head, "--not"];
    args.extend(known.iter().map(String::as_str));
    let out = git(&state.worktree, &args)?;
    out.trim().parse().map_err(|_| "git rev-list returned an unexpected result".to_string())
}

/// 與 `git worktree remove` 的條件相同：index 有 gitlink，或 git 目錄內有 submodule 的庫。
fn has_submodules(worktree: &Path) -> Result<bool, String> {
    const GITLINK: &str = "160000 ";
    if git(worktree, &["ls-files", "--stage"])?.lines().any(|line| line.starts_with(GITLINK)) {
        return Ok(true);
    }
    let git_dir = git(worktree, &["rev-parse", "--absolute-git-dir"])?;
    Ok(Path::new(git_dir.trim_end_matches('\n')).join("modules").is_dir())
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let output = repo_git::command(dir, args).map_err(|e| e.to_string())?.output();
    let output = output.map_err(|e| format!("cannot run git: {e}"))?;
    if !output.status.success() {
        return Err(format!("git {} failed: {}", args[0], String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(all(test, unix))]
mod tests;
