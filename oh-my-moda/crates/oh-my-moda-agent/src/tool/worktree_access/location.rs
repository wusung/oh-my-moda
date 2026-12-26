//! worktree 與寫入目標的實際位置（REQ-189 FR-189-16、19，D-228、D-235）。
//!
//! repo 的內容可以帶符號連結，因此位置一律以解析後的路徑判斷；無法解析時視為在專案外。
//! 呼叫端必須使用這裡回傳的路徑，不得再用原本的路徑，否則檢查與使用的會是不同位置。

use super::repo::rev_parse_path;
use super::WORKTREES_DIR;
use crate::prompt_text::prompt_text;
use anyhow::{anyhow, bail, Context, Result};
use oh_my_moda_config::permission::resolve::resolve_path;
use std::path::{Component, Path, PathBuf};
use crate::exec_cwd;
use std::{fs, io};

/// 在 `<base>/<dir>/<name>` 建立 worktree 之前的檢查；`base` 必須是既存的目錄。不建立任何內容。
///
/// `dir` 與完整目標都必須在專案內。回傳解析後的完整目標。
pub fn new_worktree(base: &Path, dir: &str, name: &str) -> Result<PathBuf> {
    let check = || {
        let root = toplevel()?;
        let parent = resolve_inside(&base.join(dir), &root)?;
        resolve_inside(&parent.join(name), &root)
    };
    check().map_err(|e: anyhow::Error| anyhow!("Refusing to create worktree {}: {e:#}", quoted(Path::new(name))))
}

/// 已解析的 `target` 是否在目前目錄的 `.claude/worktrees/` 內，且該目錄本身在專案內。
/// 不是時，錯誤說明原因。
pub fn check_inside_worktrees_dir(target: &Path) -> Result<()> {
    let worktrees = resolve_inside(&exec_cwd::current()?.join(WORKTREES_DIR), &toplevel()?)?;
    if !target.starts_with(&worktrees) {
        bail!("it is outside {}", quoted(&worktrees));
    }
    Ok(())
}

/// 寫入 `path`（可為相對路徑）時實際落在的位置：連結展開到最終指向，該位置不存在也一樣。
/// 連結循環、沒有權限時回傳錯誤，不退回連結本身的路徑。
pub(super) fn destination(path: &Path) -> io::Result<PathBuf> {
    let cwd = exec_cwd::current()?;
    resolve_path(path, &cwd).ok_or_else(|| io::Error::other("symbolic link loop or no permission"))
}

/// 訊息中的路徑：控制字元改以看得見的寫法顯示。
pub fn quoted(path: &Path) -> String {
    prompt_text("'", &path.display().to_string()) + "'"
}

fn toplevel() -> Result<PathBuf> {
    let root = rev_parse_path(&exec_cwd::current()?, "--show-toplevel").context("cannot find the root of this git repository")?;
    fs::canonicalize(&root).with_context(|| format!("cannot resolve {}", quoted(&root)))
}

fn resolve_inside(path: &Path, root: &Path) -> Result<PathBuf> {
    let real = resolve(path).with_context(|| format!("cannot resolve {}", quoted(path)))?;
    if !real.starts_with(root) {
        bail!("{} resolves to {}, which is outside the project {}", quoted(path), quoted(&real), quoted(root));
    }
    Ok(real)
}

/// 同 [`destination`]，但用於即將建立目錄的位置，因此更嚴格：最深的既存祖先必須能完整解析。
/// 指向不存在位置的連結、一般檔案之下的路徑、不存在的部分含 `..` 都回傳錯誤。
fn resolve(path: &Path) -> io::Result<PathBuf> {
    let missing = |p: &&Path| p.symlink_metadata().is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
    let existing = path.ancestors().find(|p| !missing(p)).ok_or(io::ErrorKind::NotFound)?;
    fs::canonicalize(existing)?;
    if path.strip_prefix(existing).is_ok_and(|rest| rest.components().any(|c| c == Component::ParentDir)) {
        return Err(io::ErrorKind::NotFound.into());
    }
    destination(path)
}

#[cfg(all(test, unix))]
mod tests;
