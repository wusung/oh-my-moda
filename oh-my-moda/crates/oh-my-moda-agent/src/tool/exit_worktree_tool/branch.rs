//! 移除 worktree 之後，刪除 ommd 為它建立的分支（REQ-189 FR-189-26，D-249）。

use crate::repo_git;
use crate::tool::worktree_access::state::WorktreeState;
use crate::tool::worktree_access::WORKTREES_DIR;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// `ommd --worktree <名稱>` 的上層目錄。
const FLAG_DIR: &str = ".ommd-worktrees";

/// worktree 的 git 目錄中，記錄 rebase 或 bisect 結束後要回到或更新的分支的檔案。
const IN_PROGRESS: [&str; 4] = ["rebase-merge/head-name", "rebase-merge/update-refs", "rebase-apply/head-name", "BISECT_START"];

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

/// 刪除 `created`。`Ok` 與 `Err` 都是給使用者的說明；`Err` 表示分支沒有刪除。
///
/// 是否有變更由 [`super::Changes`] 判斷，不用 `git branch -d`：它比對主工作樹的 HEAD，本機分支落後時
/// 會拒絕刪除。`current` 是移除前 worktree 所在的分支，`commit` 是檢查（或核准）時的 HEAD；分支已不指向
/// 這個 commit 時保留。比對與刪除由 `git update-ref` 一次完成，中間不會遺失別人加上的 commit。
pub(super) fn delete(
    main: &Path,
    common_dir: &Path,
    created: Option<&str>,
    current: Option<&str>,
    commit: Option<&str>,
) -> Result<String, String> {
    let Some(name) = created else {
        return Err("no branch was deleted: the branch created for this worktree is unknown".into());
    };
    if current != Some(name) {
        let on = current.map_or_else(|| "was not on a branch, or git could not tell".to_string(), |b| format!("was on branch {b}"));
        return Err(format!("no branch was deleted: the worktree {on}; the branch created for it is {name}"));
    }
    let kept = |reason: String| {
        format!("kept branch {name} ({reason}). Check that it has nothing you need before you delete it with `git branch -D {name}`")
    };
    let commit = commit.ok_or_else(|| kept("its commit could not be read".into()))?;
    unused(main, common_dir, name).map_err(kept)?;
    run(main, &["update-ref", "--no-deref", "-d", &format!("refs/heads/{name}"), commit]).map_err(kept)?;
    Ok(match remove_config(main, name) {
        Ok(()) => format!("deleted branch {name}"),
        Err(e) => format!("deleted branch {name}, but its settings in the git config remain ({e})"),
    })
}

/// 分支沒有在任何 worktree 使用。`update-ref` 不檢查這一點；條件與 `git branch -D` 相同，
/// 包括正在 rebase 或 bisect、HEAD 暫時不在分支上的情況。
fn unused(main: &Path, common_dir: &Path, name: &str) -> Result<(), String> {
    let full = format!("refs/heads/{name}");
    let at = run(main, &["for-each-ref", "--format=%(worktreepath)", &full])?;
    if !at.trim().is_empty() {
        return Err(format!("it is used by the worktree at {}", at.trim()));
    }
    let linked = match fs::read_dir(common_dir.join("worktrees")) {
        Ok(entries) => entries.map(|entry| entry.map(|e| e.path())).collect::<Result<Vec<_>, _>>(),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    };
    let linked = linked.map_err(|e| format!("cannot list the worktrees: {e}"))?;
    for dir in linked.iter().map(PathBuf::as_path).chain([common_dir]) {
        for file in IN_PROGRESS {
            let path = dir.join(file);
            match fs::read(&path) {
                Ok(text) if String::from_utf8_lossy(&text).lines().any(|line| line == full || line == name) => {
                    return Err(format!("it is used by a rebase or bisect in progress: {}", path.display()));
                }
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(format!("cannot read {}: {e}", path.display())),
                _ => {}
            }
        }
    }
    Ok(())
}

/// 刪除 `branch.<name>` 設定區段（例如 `git push -u` 留下的 upstream），以免之後的同名分支沿用。
fn remove_config(main: &Path, name: &str) -> Result<(), String> {
    let section = format!("branch.{name}");
    let keys = run(main, &["config", "--local", "--name-only", "-z", "--list"])?;
    // 分支名稱可以含 `.`：`branch.a.b.remote` 屬於分支 `a.b`，不屬於 `a`。
    let own = |key: &str| key.strip_prefix(&section).and_then(|k| k.strip_prefix('.')).is_some_and(|k| !k.contains('.'));
    if keys.split('\0').any(own) {
        run(main, &["config", "--local", "--remove-section", &section])?;
    }
    Ok(())
}

/// 在主工作樹執行 git，回傳輸出。
fn run(main: &Path, args: &[&str]) -> Result<String, String> {
    let output = repo_git::command(main, args).map_err(|e| e.to_string())?.output();
    let output = output.map_err(|e| format!("cannot run git: {e}"))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<&str> = stderr.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("hint:")).collect();
    Err(if lines.is_empty() { format!("git {} failed: {}", args[0], output.status) } else { lines.join("; ") })
}

#[cfg(test)]
mod tests;
