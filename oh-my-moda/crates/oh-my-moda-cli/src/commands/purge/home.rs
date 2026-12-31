//! `purge` 使用的家目錄（D-402、FR-069-22）。

use std::ffi::OsString;
use std::path::PathBuf;

/// 只接受絕對路徑的 `HOME`。空字串、相對路徑與未設定都拒絕：
/// `dirs::home_dir()` 會把空字串退回系統帳號的家目錄，相對路徑則會指向專案內。
pub(super) fn purge_home(value: Option<OsString>) -> Result<PathBuf, &'static str> {
    value.map(PathBuf::from).filter(|home| home.is_absolute()).ok_or("HOME is not an absolute path")
}

#[cfg(test)]
mod tests;
