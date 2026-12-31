//! `purge` 使用的家目錄（D-402、FR-069-22）。

use std::path::PathBuf;

/// Unix 只接受絕對路徑的 `HOME`，不得退回其他目錄：`dirs::home_dir()` 會把空字串退回系統帳號的
/// 家目錄，相對路徑則會指向專案內。通過後其他地方的 `dirs::home_dir()` 是同一個值。
#[cfg(unix)]
pub(super) fn purge_home() -> Result<PathBuf, &'static str> {
    absolute(std::env::var_os("HOME"))
}

/// 其他平台通常沒有 `HOME`，`dirs::home_dir()` 也不看它。
#[cfg(not(unix))]
pub(super) fn purge_home() -> Result<PathBuf, &'static str> {
    dirs::home_dir().ok_or("cannot determine home directory")
}

#[cfg(unix)]
fn absolute(value: Option<std::ffi::OsString>) -> Result<PathBuf, &'static str> {
    value.map(PathBuf::from).filter(|home| home.is_absolute()).ok_or("HOME is not an absolute path")
}

#[cfg(all(test, unix))]
mod tests;
