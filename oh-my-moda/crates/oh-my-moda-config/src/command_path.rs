//! 依 PATH 找出指令實際執行的檔案，判斷是否由工作目錄提供（D-140、D-172 共用）。
//!
//! 每次判定都重新尋找、不快取：前一個工具呼叫可能剛寫入同名檔。

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::permission::path_within;
use crate::permission::resolve::resolve_path;

#[cfg(unix)]
fn is_executable(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_: &std::fs::Metadata) -> bool {
    true
}

/// `name` 依 `path`（PATH 的值）找到的第一個執行檔。空的或相對的元件以 `cwd` 計算。
pub fn find_command(name: &str, path: &OsStr, cwd: &Path) -> Option<PathBuf> {
    std::env::split_paths(path)
        .map(|dir| cwd.join(dir).join(name))
        .find(|file| std::fs::metadata(file).is_ok_and(|m| m.is_file() && is_executable(&m)))
}

/// `name` 執行的檔案是否確定在工作目錄 `dirs` 之外。`name` 含 `/`、找不到、無法解析，
/// 或檔案所在位置、符號連結的實際位置在工作目錄內，都回 `false`。
pub fn runs_outside_dirs(name: &str, path: Option<&OsStr>, cwd: &Path, dirs: &[PathBuf]) -> bool {
    if name.is_empty() || name.contains('/') {
        return false;
    }
    let Some(file) = path.and_then(|p| find_command(name, p, cwd)) else { return false };
    let outside = |p: &Path| resolve_path(p, cwd).is_some_and(|r| !dirs.iter().any(|d| path_within(&r, d)));
    file.parent().is_some_and(outside) && outside(&file)
}

#[cfg(all(test, unix))]
mod tests;
