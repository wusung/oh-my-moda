//! 「讀出 JSON 物件、改完寫回」的共用讀寫（D-410）：無法安全解讀的既有檔案一律回錯，不當成空檔覆寫。
//! 錯誤訊息只含路徑與行列，不含檔案內容（憑證檔也走這裡）。

use crate::file_update::in_place;
use serde_json::{Map, Value};
use std::io::Write;
use std::path::{Path, PathBuf};

/// 讀寫失敗的原因；任一種都不改動既有檔案。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonError {
    /// 目錄或檔案本身是符號連結。
    Link(PathBuf),
    /// 內容不是合法的 JSON 物件。
    Invalid(String),
    /// 讀寫失敗。
    Io(String),
}

impl std::fmt::Display for JsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Link(path) => write!(f, "路徑經過符號連結，不寫入：{}", path.display()),
            Self::Invalid(reason) => write!(f, "{reason}；為保護原內容，未覆寫"),
            Self::Io(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for JsonError {}

/// `dir` 與 `path` 本身都不得是符號連結。
pub fn reject_links(dir: &Path, path: &Path) -> Result<(), JsonError> {
    for target in [dir, path] {
        if std::fs::symlink_metadata(target).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(JsonError::Link(target.to_path_buf()));
        }
    }
    Ok(())
}

/// 讀取既有檔案；不是 JSON 物件就回傳錯誤。
pub fn read_object(path: &Path) -> Result<Map<String, Value>, JsonError> {
    parse(path, &read_text(path).map_err(|e| unreadable(path, &e))?)
}

/// 同 [`read_object`]，但檔案不存在或全空白視為空物件。
pub fn read_object_or_empty(path: &Path) -> Result<Map<String, Value>, JsonError> {
    match read_text(path) {
        Ok(text) if text.trim().is_empty() => Ok(Map::new()),
        Ok(text) => parse(path, &text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Map::new()),
        Err(e) => Err(unreadable(path, &e)),
    }
}

fn read_text(path: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

fn unreadable(path: &Path, e: &std::io::Error) -> JsonError {
    JsonError::Io(format!("無法讀取 {}：{e}", path.display()))
}

fn parse(path: &Path, text: &str) -> Result<Map<String, Value>, JsonError> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(JsonError::Invalid(format!("{} 的頂層必須是 JSON 物件", path.display()))),
        Err(e) => Err(JsonError::Invalid(format!(
            "{} 不是合法的 JSON（第 {} 行第 {} 欄）",
            path.display(),
            e.line(),
            e.column()
        ))),
    }
}

/// 既有檔案原地寫入（inode 與權限不變、符號連結保留）；不存在時以同目錄暫存檔寫入後改名，權限 0600。
/// 不可一律改名取代：執行中沙箱對受保護檔案的唯讀掛載會因此失效（D-375）。
pub fn write_file(dir: &Path, path: &Path, root: &Map<String, Value>) -> Result<(), JsonError> {
    let dir = if dir.as_os_str().is_empty() { Path::new(".") } else { dir };
    let io = |e: std::io::Error| JsonError::Io(format!("無法寫入 {}：{e}", path.display()));
    std::fs::create_dir_all(dir).map_err(io)?;
    let mut text = serde_json::to_string_pretty(root).map_err(|e| JsonError::Io(format!("無法序列化設定：{e}")))?;
    text.push('\n');
    if in_place::overwrite(path, text.as_bytes(), None).map_err(io)? {
        return Ok(());
    }
    // 指向尚不存在檔案的連結：寫到目標，不用改名蓋掉連結。
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return create_through_link(path, text.as_bytes()).map_err(io);
    }
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(io)?;
    tmp.write_all(text.as_bytes()).map_err(io)?;
    tmp.persist(path).map_err(|e| io(e.error))?;
    Ok(())
}

/// 建立連結指向的檔案；Unix 上權限 0600，不隨 umask。
fn create_through_link(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)?.write_all(content)
}

#[cfg(test)]
mod tests;
