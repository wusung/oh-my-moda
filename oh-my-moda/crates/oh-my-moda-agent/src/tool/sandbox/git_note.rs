//! 沙箱內 git 寫入被拒時的說明（NFR-073-04、AC-073-35）。
//!
//! 兩種原因，說明不同，不可只給一種：
//! - 受保護的位置（`config`、`hooks`、`commondir`、`modules`、`worktrees`、`alternates` 與子目錄）：沙箱內一律唯讀，
//!   `allowWrite` 不會開放，請在沙箱外執行。
//! - 整個 `.git` 唯讀（例如從子目錄啟動，工作目錄不是 repo 根目錄）：沙箱不開放整個 `.git`，請從 repo 根目錄啟動，
//!   或以 `sandbox.filesystem.allowWrite` 加入該 `.git`。

use std::path::{Component, Path};

/// 這些名稱（`.git` 之下）即使沒有其他線索，也視為受保護的位置。
const PROTECTED: [&str; 7] = ["config", "config.worktree", "commondir", "hooks", "modules", "worktrees", "alternates"];

/// 被拒的訊息（`bwrap` 唯讀掛載、`Device or resource busy`，以及 git 的對應訊息）。
const DENIED: [&str; 5] = ["Read-only file system", "Device or resource busy", "Permission denied", "could not write config file", "could not create directory of"];

/// 輸出含 git 寫入被拒的訊息時，回傳對應的說明；找不到 `.git` 路徑或沒有被拒的訊息時回傳 `None`。
pub(super) fn note(text: &str) -> Option<String> {
    if !DENIED.iter().any(|m| text.contains(m)) {
        return None;
    }
    let path = text.split(|c: char| c.is_whitespace() || "'\"`:,;()".contains(c)).map(Path::new).find(|p| git_dir_of(p).is_some())?;
    let git = git_dir_of(path)?;
    let protected = path.strip_prefix(&git).ok().is_some_and(|rest| {
        rest.components().any(|c| matches!(c, Component::Normal(name) if PROTECTED.contains(&name.to_str().unwrap_or_default())))
    });
    if protected {
        Some(format!(
            "`{}` 在沙箱內一律唯讀（git 會依其內容執行或載入程式），請在沙箱外執行此操作。allowWrite 不會開放這些位置，不要加入。",
            path.display()
        ))
    } else {
        Some(format!(
            "`{}` 在沙箱內唯讀：沙箱不開放工作目錄不是 repo 根目錄時的整個 `.git`。請從 repo 根目錄啟動，或在 sandbox.filesystem.allowWrite 加入該 `.git`。",
            git.display()
        ))
    }
}

/// `path` 中第一個名為 `.git` 的元件（含）之前的部分。
fn git_dir_of(path: &Path) -> Option<std::path::PathBuf> {
    let mut out = std::path::PathBuf::new();
    for c in path.components() {
        out.push(c);
        if matches!(c, Component::Normal(name) if name == ".git") {
            return Some(out);
        }
    }
    None
}

#[cfg(test)]
mod tests;
