//! git 目錄的判定與保護（REQ-073 FR-073-19，SA-353）。只讀檔案，不執行 git。
//!
//! 一個 git 目錄（一般 repo 的 `.git`、主 git 目錄、巢狀 repo、子模組）的保護由 [`protected_in_gitdir`] 負責；
//! 可寫的根目錄只要本身是 git 目錄（[`is_gitdir`]）就套用，與它怎麼被加入可寫無關（連結、相對路徑、allowWrite 皆然）。
//! linked worktree 由 [`linked_worktree`] 辨識，其主 git 目錄才開放寫入。

use super::super::placeholder::Mark;
use std::ffi::OsStr;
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

/// 巢狀 repo 的 `.git` 目錄（`scan_nested` 找到的）。精簡清單：啟動時間的成本隨掛載總數大約成平方成長（SA-353 審查）。
/// `config`、`hooks`、`commondir` 一律保護；`config.worktree`、`modules`、`worktrees` 依條件；`objects/info/alternates` 不列（`objects` 本身可寫，擋這個檔沒有效果）。
pub(super) fn protected_nested(gitdir: &Path) -> Vec<(PathBuf, Mark)> {
    let at = |f: &str| gitdir.join(f);
    let mut out = vec![(at("config"), Mark::GitComment), (at("hooks"), Mark::GitDir), (at("commondir"), Mark::GitCommonDir)];
    // config 含 worktreeConfig 或 include 時可能讀到 config.worktree；讀不到 config 也保護。
    let risky = std::fs::read_to_string(at("config")).map_or(true, |text| {
        let text = text.to_ascii_lowercase();
        text.contains("worktreeconfig") || text.contains("include")
    });
    if risky || at("config.worktree").symlink_metadata().is_ok() {
        out.push((at("config.worktree"), Mark::GitComment));
    }
    // `git submodule update` 會沿用已存在的 modules/<名稱>；有 .gitmodules 即可能建立。
    let submodules = gitdir.parent().is_some_and(|work| work.join(".gitmodules").symlink_metadata().is_ok());
    if submodules || at("modules").symlink_metadata().is_ok() {
        out.push((at("modules"), Mark::GitDir));
    }
    if at("worktrees").symlink_metadata().is_ok() {
        out.push((at("worktrees"), Mark::GitDir));
    }
    out
}

/// linked worktree 自己的 git 目錄（`<主>/worktrees/<名稱>`）內唯讀的檔案與目錄。目錄本身可寫。
/// `modules` 與主 git 目錄一致：唯讀，其中的子模組另外開放（SA-353 審查第 2 點）。
pub(super) fn protected_in_worktree(own: &Path) -> Vec<(PathBuf, Mark)> {
    vec![
        (own.join("commondir"), Mark::GitCommonDir),
        (own.join("gitdir"), Mark::GitComment),
        (own.join("config.worktree"), Mark::GitComment),
        (own.join("modules"), Mark::GitDir),
    ]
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

/// `workdir` 之下（不含 `workdir/.git`）所有 `.git` 項目：巢狀 repo 的目錄、子模組工作目錄的 `.git` 檔。
///
/// 不跟隨連結，不進入 `.git` 內部，不因 `.gitignore` 或目錄名稱略過（被忽略的目錄同樣能逃逸）。
pub(super) fn scan_nested(workdir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![workdir.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue }; // `DirEntry::file_type` 不跟隨連結
            if entry.file_name().as_os_str() == OsStr::new(".git") {
                if dir != workdir {
                    found.push(entry.path());
                }
                continue; // 不進入 `.git`
            }
            if kind.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    found.sort();
    found
}

/// `gitdir/modules` 之下所有子模組的 git 目錄（名稱可含 `/`，可巢狀）。子模組的 `modules` 同樣遞迴列出。
///
/// 每一層都必須是真正的目錄（不跟隨連結），且解析後仍在 `gitdir` 的實際路徑之下；否則整個子樹不列出
/// （SA-353 審查：`evil/.git/modules -> 工作目錄外` 會開放工作目錄外的 git 目錄）。
pub(super) fn module_dirs(gitdir: &Path) -> Vec<PathBuf> {
    /// 真正的目錄，且解析後在 `root` 之下。
    fn within(path: &Path, root: &Path) -> bool {
        path.symlink_metadata().is_ok_and(|meta| meta.is_dir()) && path.canonicalize().is_ok_and(|real| real.starts_with(root))
    }
    fn collect(dir: &Path, root: &Path, out: &mut Vec<PathBuf>) {
        if !within(dir, root) {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let path = entry.path();
            if !within(&path, root) {
                continue;
            }
            if is_gitdir(&path) {
                out.push(path.clone());
                collect(&path.join("modules"), root, out);
            } else {
                collect(&path, root, out);
            }
        }
    }
    let Ok(root) = gitdir.canonicalize() else { return Vec::new() };
    let mut out = Vec::new();
    collect(&gitdir.join("modules"), &root, &mut out);
    out.sort();
    out
}

/// 檔案第一行去掉結尾空白。
fn read_line(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok().map(|s| s.trim_end().to_string())
}

#[cfg(test)]
mod tests;
