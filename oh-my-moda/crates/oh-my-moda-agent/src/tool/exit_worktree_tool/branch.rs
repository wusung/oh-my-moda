//! 移除 worktree 之後，刪除 ommd 為它建立的分支（REQ-189 FR-189-26，D-249）。

use crate::repo_git;
use crate::tool::worktree_access::state::WorktreeState;
use crate::tool::worktree_access::WORKTREES_DIR;
use std::path::Path;

/// `ommd --worktree <名稱>` 的上層目錄。
const FLAG_DIR: &str = ".ommd-worktrees";

/// ommd 為 `state` 的 worktree 建立的分支。舊的狀態檔沒有記錄，改由建立時的命名規則得出：
/// `.claude/worktrees/worktree-<名稱>` 與 `.ommd-worktrees/<名稱>` 的分支都與目錄同名。
pub(super) fn created(state: &WorktreeState) -> Option<String> {
    if state.branch.is_some() {
        return state.branch.clone();
    }
    let is_parent = |dir: &&Path| dir.ends_with(WORKTREES_DIR) || dir.ends_with(FLAG_DIR);
    let parent = state.worktree.ancestors().skip(1).find(is_parent)?;
    Some(state.worktree.strip_prefix(parent).ok()?.to_str()?.to_string())
}

/// 刪除 `created`；移除前 worktree 不在這個分支上（`current`）時保留。`Err` 說明分支沒有刪除的原因。
/// `force` 只在使用者核准捨棄變更後使用。
pub(super) fn delete(main: &Path, created: Option<&str>, current: Option<&str>, force: bool) -> Result<String, String> {
    let Some(name) = created else {
        return Err("no branch was deleted: the branch created for this worktree is unknown".into());
    };
    if current != Some(name) {
        let on = current.map_or_else(|| "was not on a branch, or git could not tell".to_string(), |b| format!("was on branch {b}"));
        return Err(format!("no branch was deleted: the worktree {on}; the branch created for it is {name}"));
    }
    run(main, if force { "-D" } else { "-d" }, name).map(|()| name.to_string()).map_err(|reason| {
        format!("kept branch {name} because git did not delete it ({reason}). To delete it anyway, run `git branch -D {name}`")
    })
}

fn run(main: &Path, flag: &str, name: &str) -> Result<(), String> {
    let output = repo_git::command(main, &["branch", flag, "--", name]).map_err(|e| e.to_string())?.output();
    let output = output.map_err(|e| format!("cannot run git: {e}"))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<&str> = stderr.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("hint:")).collect();
    Err(if lines.is_empty() { format!("git branch failed: {}", output.status) } else { lines.join("; ") })
}

#[cfg(test)]
mod tests;
