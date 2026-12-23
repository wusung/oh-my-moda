//! worktree 與狀態檔的實際位置（REQ-189 FR-189-16，D-228）。
//!
//! repo 的內容可以帶符號連結，因此位置一律以解析後的路徑判斷；無法解析時視為在專案外。
//! 呼叫端必須使用這裡回傳的路徑，不得再用原本的路徑，否則檢查與使用的會是不同位置。

use super::{git_rev_parse, repo_root, STATE_FILE, WORKTREES_DIR};
use crate::prompt_text::prompt_text;
use anyhow::{anyhow, bail, Context, Result};
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// 可以建立的新 worktree。
pub struct NewWorktree {
    pub path: PathBuf,
    /// 建立後交給 [`super::write_state`]。
    pub state_file: PathBuf,
}

/// 在 `<base>/<dir>/<name>` 建立 worktree 之前的檢查；`base` 必須是既存的目錄。不建立任何內容。
///
/// `dir`、完整目標與狀態檔都必須在專案內。
pub fn new_worktree(base: &Path, dir: &str, name: &str) -> Result<NewWorktree> {
    let check = || {
        let root = toplevel()?;
        let parent = resolve_inside(&base.join(dir), &root)?;
        let path = resolve_inside(&parent.join(name), &root)?;
        Ok(NewWorktree { path, state_file: state_file()? })
    };
    check().map_err(|e: anyhow::Error| anyhow!("Refusing to create worktree {}: {e:#}", quoted(Path::new(name))))
}

/// 已解析的 `target` 是否在目前目錄的 `.claude/worktrees/` 內，且該目錄本身在專案內。
/// 不是時，錯誤說明原因。
pub fn check_inside_worktrees_dir(target: &Path) -> Result<()> {
    let worktrees = resolve_inside(&env::current_dir()?.join(WORKTREES_DIR), &toplevel()?)?;
    if !target.starts_with(&worktrees) {
        bail!("it is outside {}", quoted(&worktrees));
    }
    Ok(())
}

/// 狀態檔的實際位置；不在庫根內（包括狀態檔本身是連結）時回傳錯誤。
///
/// 以庫根而非目前 worktree 的 toplevel 比對：在 linked worktree 內，狀態檔仍在主庫。
pub fn state_file() -> Result<PathBuf> {
    let cwd = env::current_dir()?;
    let root = cwd.join(repo_root().unwrap_or_default());
    let root = fs::canonicalize(&root).with_context(|| format!("cannot resolve {}", quoted(&root)))?;
    resolve_inside(&root.join(WORKTREES_DIR).join(STATE_FILE), &root)
}

/// 訊息中的路徑：控制字元改以看得見的寫法顯示。
pub fn quoted(path: &Path) -> String {
    prompt_text("'", &path.display().to_string()) + "'"
}

fn toplevel() -> Result<PathBuf> {
    let root = git_rev_parse(Path::new("."), "--show-toplevel").context("cannot find the root of this git repository")?;
    fs::canonicalize(&root).with_context(|| format!("cannot resolve {}", quoted(Path::new(&root))))
}

fn resolve_inside(path: &Path, root: &Path) -> Result<PathBuf> {
    let real = resolve(path).with_context(|| format!("cannot resolve {}", quoted(path)))?;
    if !real.starts_with(root) {
        bail!("{} resolves to {}, which is outside the project {}", quoted(path), quoted(&real), quoted(root));
    }
    Ok(real)
}

/// 解析符號連結。路徑還不存在時，解析最深的既存祖先再接回其餘部分。
///
/// 與 `canonicalize_target` 不同，沒有退路：指向不存在位置的連結、不存在的部分含 `..`、
/// 沒有權限等都回傳錯誤。
fn resolve(path: &Path) -> io::Result<PathBuf> {
    let mut missing = Vec::new();
    let mut current = path;
    loop {
        let error = match fs::canonicalize(current) {
            Ok(real) => return Ok(missing.iter().rev().fold(real, |real, name| real.join(name))),
            Err(e) => e,
        };
        // 名稱存在卻無法解析，表示它是斷掉的連結；git 會在連結的目標建立檔案。
        if error.kind() != io::ErrorKind::NotFound || fs::symlink_metadata(current).is_ok() {
            return Err(error);
        }
        let (Some(name), Some(parent)) = (current.file_name(), current.parent()) else { return Err(error) };
        missing.push(name);
        current = parent;
    }
}

#[cfg(all(test, unix))]
mod tests;
