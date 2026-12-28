//! git 目錄的判定與保護（REQ-073 FR-073-19，SA-353）。只讀檔案，不執行 git。
//!
//! 一個 git 目錄（一般 repo 的 `.git`、主 git 目錄、巢狀 repo、子模組）的保護由 [`protected_in_gitdir`] 負責；
//! linked worktree 由 [`linked_worktree`] 辨識，其主 git 目錄才開放寫入。

use std::path::{Path, PathBuf};

/// 唯讀的檔案與目錄（相對於 git 目錄）。`config`、`hooks` 不存在時仍保護（既有行為）。
const ALWAYS: [&str; 2] = ["config", "hooks"];
/// 存在時才保護。不存在時擺佔位會讓 git 讀到錯誤內容（見 SA-353 裁決 6），由佔位實作一併處理。
const IF_PRESENT: [&str; 5] = ["config.worktree", "commondir", "objects/info/alternates", "worktrees", "modules"];

/// 一個 git 目錄內必須唯讀的位置。
pub(super) fn protected_in_gitdir(gitdir: &Path) -> Vec<PathBuf> {
    let present = IF_PRESENT.iter().map(|f| gitdir.join(f)).filter(|p| p.symlink_metadata().is_ok());
    ALWAYS.iter().map(|f| gitdir.join(f)).chain(present).collect()
}

/// linked worktree 自己的 git 目錄（`<主>/worktrees/<名稱>`）內唯讀的檔案。目錄本身可寫。
pub(super) fn protected_in_worktree(own: &Path) -> Vec<PathBuf> {
    ["commondir", "gitdir", "config.worktree"].iter().map(|f| own.join(f)).collect()
}

/// `workdir` 是 linked worktree 時回傳 `(主 git 目錄, worktree 自己的 git 目錄)`。
///
/// 只看 `workdir/.git`，必須是一般檔案（不跟隨連結）。四項都符合才開放：
/// 1. 內容指向 `<主>/worktrees/<名稱>`；2. 該處的 `gitdir` 指回這個 `.git`；
/// 3. 該處的 `commondir` 解析後就是 `<主>`；4. `<主>` 有 `HEAD`、`objects`、`refs`。
pub(super) fn linked_worktree(workdir: &Path) -> Option<(PathBuf, PathBuf)> {
    let dotgit = workdir.join(".git");
    if !std::fs::symlink_metadata(&dotgit).ok()?.is_file() {
        return None;
    }
    let own = PathBuf::from(read_line(&dotgit)?.strip_prefix("gitdir: ")?);
    let own = if own.is_absolute() { own } else { workdir.join(own) };
    if own.parent()?.file_name()? != "worktrees" {
        return None;
    }
    let main = own.parent()?.parent()?.to_path_buf();
    // 回指：`gitdir` 必須是這個工作目錄的 `.git`。
    let back = PathBuf::from(read_line(&own.join("gitdir"))?);
    let same_dir = back.parent()?.canonicalize().ok()? == workdir.canonicalize().ok()?;
    if back.file_name()? != ".git" || !same_dir {
        return None;
    }
    // 共同目錄必須是主 git 目錄。
    let common = own.join(read_line(&own.join("commondir"))?);
    if common.canonicalize().ok()? != main.canonicalize().ok()? {
        return None;
    }
    if !["HEAD", "objects", "refs"].iter().all(|f| main.join(f).exists()) {
        return None;
    }
    Some((main, own))
}

/// 檔案第一行去掉結尾空白。
fn read_line(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|s| s.trim_end().to_string())
}

#[cfg(test)]
mod tests;
