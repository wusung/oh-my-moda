//! 依 PATH 找出指令實際執行的檔案，判斷是否由工作目錄提供（D-140、D-172 共用）。
//!
//! 每次判定都重新尋找、不快取：前一個工具呼叫可能剛寫入同名檔。

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::permission::path_within;
use crate::permission::resolve::resolve_path;

/// 目前使用者能否執行（以有效 UID／GID 判斷，與 shell 搜尋 PATH 相同），不是任一執行位元。
#[cfg(unix)]
pub(crate) fn is_executable(file: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(path) = std::ffi::CString::new(file.as_os_str().as_bytes()) else { return false };
    // SAFETY: `path` 是以 NUL 結尾的有效字串，呼叫期間不會釋放。
    unsafe { libc::faccessat(libc::AT_FDCWD, path.as_ptr(), libc::X_OK, libc::AT_EACCESS) == 0 }
}

#[cfg(not(unix))]
pub(crate) fn is_executable(_: &Path) -> bool {
    true
}

/// 目前使用者能否進入這個目錄。
pub(crate) fn is_searchable(dir: &Path) -> bool {
    is_executable(dir)
}

/// `name` 依 `path`（PATH 的值）找到的第一個執行檔。空的或相對的元件以 `cwd` 計算。
pub fn find_command(name: &str, path: &OsStr, cwd: &Path) -> Option<PathBuf> {
    std::env::split_paths(path)
        .map(|dir| cwd.join(dir).join(name))
        .find(|file| std::fs::metadata(file).is_ok_and(|m| m.is_file()) && is_executable(file))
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
