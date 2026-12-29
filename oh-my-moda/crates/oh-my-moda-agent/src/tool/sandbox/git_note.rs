//! 沙箱內 git 寫入被拒時的說明（NFR-073-04、AC-073-35）。
//!
//! 逐行判斷：只有同一行同時含有寫入被拒的訊息與 `.git` 路徑，才加上說明。判斷只看 `.git` 之下的**位置**，
//! 不看任一層的名稱（分支名稱叫 `config`、worktree 名稱叫 `index.lock` 都不影響）。
//! 兩種說明：
//! - 受保護的位置：沙箱內一律唯讀，`allowWrite` 不會開放，請在沙箱外執行。
//! - 其餘（`index.lock`、`refs/…`、`objects/…` 等）：整個 `.git` 唯讀，因為工作目錄不是 repo 或 worktree 的根目錄。

use std::path::{Component, Path, PathBuf};

/// 寫入被拒的訊息：唯讀掛載得到的兩種（`Read-only file system`、`Device or resource busy`），以及 git 的對應行。
const DENIED: [&str; 4] = ["Read-only file system", "Device or resource busy", "could not write config file", "could not create directory of"];

/// `.git` 之下、直接列出即受保護的項目。
const PROTECTED: [&str; 5] = ["config", "config.worktree", "commondir", "gitdir", "hooks"];

/// 子模組名稱（可含 `/`）之後，遇到這些項目即是名稱的結束。獨立清單：`refs`、`objects` 等不得被當成受保護項目。
const KNOWN: [&str; 16] = [
    "config", "config.worktree", "commondir", "gitdir", "hooks", "HEAD", "index", "index.lock", "config.lock", "objects", "refs", "logs", "packed-refs", "info", "modules",
    "worktrees",
];

/// 輸出的第一個符合的行回傳說明；沒有符合的行回傳 `None`。
pub(super) fn note(text: &str) -> Option<String> {
    text.lines().find_map(line_note)
}

fn line_note(line: &str) -> Option<String> {
    if !DENIED.iter().any(|m| line.contains(m)) {
        return None;
    }
    let (path, git, inside) = line.split(|c: char| c.is_whitespace() || "'\"`:,;()".contains(c)).find_map(|token| {
        let (git, inside) = git_position(Path::new(token))?;
        Some((token, git, inside))
    })?;
    if is_protected(&inside) {
        // 印出該行的完整路徑（例如 `.git/config`、`/w/.git/worktrees/x`）：工作目錄為根目錄時 `.git` 大部分可寫，只說 `.git` 不正確。
        Some(format!(
            "`{path}` 在沙箱內一律唯讀（git 會依其內容執行或載入程式），請在沙箱外執行此操作。allowWrite 不會開放這些位置，不要加入。"
        ))
    } else {
        Some(format!(
            "`{}` 在沙箱內唯讀，因為工作目錄不是 repo 或 worktree 的根目錄。請從根目錄啟動，或把該路徑加入 `sandbox.filesystem.allowWrite`。",
            git.display()
        ))
    }
}

/// `path` 中第一個名為 `.git` 的元件：回傳含它的前綴，與之後的元件。
fn git_position(path: &Path) -> Option<(PathBuf, Vec<String>)> {
    let mut git = PathBuf::new();
    let mut rest = Vec::new();
    let mut found = false;
    for c in path.components() {
        if found {
            rest.push(c.as_os_str().to_str()?.to_string());
        } else {
            git.push(c);
            found = matches!(c, Component::Normal(name) if name == ".git");
        }
    }
    found.then_some((git, rest))
}

/// `.git` 之下的位置是否受保護。先剝掉 `worktrees/<名稱>/`、`modules/<名稱>/`（可重複）。
fn is_protected(inside: &[String]) -> bool {
    let mut i = 0;
    loop {
        match inside.get(i).map(String::as_str) {
            // `worktrees`、`modules` 本身，或直接在其下新增、刪除 `<名稱>`：受保護。
            Some(dir @ ("worktrees" | "modules")) => {
                if i + 1 >= inside.len() {
                    return true;
                }
                let next = if dir == "worktrees" {
                    i + 2 // worktree 名稱不含 `/`
                } else {
                    // 子模組名稱可含 `/`：到下一個已知項目為止。之後沒有任何已知項目（例如 `modules/a/b`）即是模組目錄本身：受保護。
                    match (i + 2..inside.len()).find(|&k| KNOWN.contains(&inside[k].as_str())) {
                        Some(k) => k,
                        None => return true,
                    }
                };
                if next >= inside.len() {
                    return true;
                }
                i = next;
            }
            Some(first) => return PROTECTED.contains(&first) || (first == "objects" && inside.get(i + 1).is_some_and(|s| s == "info") && inside.get(i + 2).is_some_and(|s| s == "alternates")),
            None => return true,
        }
    }
}

#[cfg(test)]
mod tests;
