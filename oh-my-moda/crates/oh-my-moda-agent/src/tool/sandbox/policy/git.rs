//! git 目錄的判定與保護（REQ-073 FR-073-19，SA-353）。只讀檔案，不執行 git。
//!
//! 一個 git 目錄（一般 repo 的 `.git`、主 git 目錄、巢狀 repo、子模組）的保護由 [`protected_in_gitdir`] 負責；
//! 可寫的根目錄只要本身是 git 目錄（[`is_gitdir`]）就套用，與它怎麼被加入可寫無關（連結、相對路徑、allowWrite 皆然）。
//! linked worktree 由 [`linked_worktree`] 辨識，其主 git 目錄才開放寫入。

use super::super::placeholder::Mark;
use std::path::{Path, PathBuf};

/// 本身是 git 目錄：有 `HEAD`、`objects`、`refs`。
pub(super) fn is_gitdir(path: &Path) -> bool {
    ["HEAD", "objects", "refs"].iter().all(|f| path.join(f).exists())
}

/// 一個 git 目錄內必須唯讀的位置，附佔位種類（不存在時使用）。
///
/// `config`、`config.worktree`、`commondir`、`hooks`、`worktrees`、`modules` 不存在時也列出，由掛載層以佔位擋住。
/// `objects/info/alternates` 只有 `objects/info` 存在時才列出：整個目錄唯讀會讓 `git gc` 失敗。
pub(super) fn protected_in_gitdir(gitdir: &Path) -> Vec<(PathBuf, Mark)> {
    let at = |f: &str| gitdir.join(f);
    let mut out = vec![
        (at("config"), Mark::GitComment),
        (at("config.worktree"), Mark::GitComment),
        (at("commondir"), Mark::GitCommonDir),
        (at("hooks"), Mark::GitDir),
        (at("worktrees"), Mark::GitDir),
        (at("modules"), Mark::GitDir),
    ];
    if gitdir.join("objects/info").is_dir() {
        out.push((at("objects/info/alternates"), Mark::GitComment));
    }
    out
}

/// linked worktree 自己的 git 目錄（`<主>/worktrees/<名稱>`）內唯讀的檔案。目錄本身可寫。
pub(super) fn protected_in_worktree(own: &Path) -> Vec<(PathBuf, Mark)> {
    vec![(own.join("commondir"), Mark::GitCommonDir), (own.join("gitdir"), Mark::GitComment), (own.join("config.worktree"), Mark::GitComment)]
}

/// `workdir` 是 linked worktree 時回傳 `(主 git 目錄, worktree 自己的 git 目錄)`，兩者都是解析後的實際路徑。
///
/// 只看 `workdir/.git`，必須是一般檔案（不跟隨連結）。相對路徑以 `workdir` 為基準（git 的 `worktree.useRelativePaths`）。
/// 四項都符合才開放：
/// 1. 內容指向 `<主>/worktrees/<名稱>`；2. 該處的 `gitdir` 指回這個 `.git`；
/// 3. 該處的 `commondir` 解析後就是 `<主>`；4. `<主>` 是 git 目錄（[`is_gitdir`]）。
pub(super) fn linked_worktree(workdir: &Path) -> Option<(PathBuf, PathBuf)> {
    let dotgit = workdir.join(".git");
    if !std::fs::symlink_metadata(&dotgit).ok()?.is_file() {
        return None;
    }
    let pointer = read_line(&dotgit)?;
    let own = workdir.join(pointer.strip_prefix("gitdir: ")?).canonicalize().ok()?;
    if own.parent()?.file_name()? != "worktrees" {
        return None;
    }
    let main = own.parent()?.parent()?.to_path_buf();
    if !is_gitdir(&main) {
        return None;
    }
    // 回指：`gitdir` 相對於 worktree 自己的目錄；必須指回這個工作目錄的 `.git`。
    let back = own.join(read_line(&own.join("gitdir"))?);
    let same_dir = back.parent()?.canonicalize().ok()? == workdir.canonicalize().ok()?;
    if back.file_name()? != ".git" || !same_dir {
        return None;
    }
    // 共同目錄必須是主 git 目錄。
    let common = own.join(read_line(&own.join("commondir"))?).canonicalize().ok()?;
    if common != main {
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
