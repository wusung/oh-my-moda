//! 不執行 git，只讀檔案判定 repo 根目錄與 worktree 的主 checkout。

use std::path::{Path, PathBuf};

/// `dir` 是否為 git repo（或 worktree、submodule）的根目錄。無法確認時視為是，信任不會因此擴大。
pub(super) fn is_root(dir: &Path) -> bool {
    match std::fs::symlink_metadata(dir.join(".git")) {
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    }
}

/// `dir` 位於 linked worktree 時，回傳主 checkout 的根目錄（實際路徑）。
///
/// `.git` 檔由資料夾內容控制，可以偽造成指向已信任的 repo；因此要求主 checkout 的
/// `.git/worktrees/<名稱>/gitdir` 指回這個 `.git` 檔，否則視為獨立 repo（`None`）。
pub(super) fn main_checkout(dir: &Path) -> Option<PathBuf> {
    let root = dir.ancestors().find(|folder| is_root(folder))?.canonicalize().ok()?;
    let git_file = root.join(".git");
    // 不跟隨符號連結：連到真實 worktree 的 `.git` 檔會通過下面的反向檢查。
    if !std::fs::symlink_metadata(&git_file).ok()?.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(&git_file).ok()?;
    let admin = root.join(trim_newline(text.strip_prefix("gitdir: ")?)).canonicalize().ok()?;
    let worktrees = admin.parent().filter(|p| p.ends_with("worktrees"))?;
    let git_dir = worktrees.parent().filter(|p| p.ends_with(".git"))?;
    let back = std::fs::read_to_string(admin.join("gitdir")).ok()?;
    let back = admin.join(trim_newline(&back));
    let points_back = back.ends_with(".git") && back.parent()?.canonicalize().ok()? == root;
    points_back.then(|| git_dir.parent().map(Path::to_path_buf))?
}

fn trim_newline(text: &str) -> &str {
    text.trim_end_matches(['\n', '\r'])
}
