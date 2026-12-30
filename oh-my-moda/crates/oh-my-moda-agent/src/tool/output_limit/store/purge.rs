//! `ommd purge` 刪除一個 session 的存檔（REQ-069 FR-069-17）。
//!
//! 與保留期清理相同，只刪 ommd 建立的檔案；另外移除 `tool-results` 內的符號連結，只刪連結本身，
//! 不動目標（AC-069-18）。其他內容保留，由呼叫端列出。

use super::{DIR_NAME, has_results, is_own_file, remove_matching};
use crate::scratchpad::is_own_dir;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// `<sessions 目錄>/<id>/` 的內容。
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Contents {
    /// 有東西可刪除時，`tool-results` 的位置。
    pub removable: Option<PathBuf>,
    /// 有不會刪除的內容：不是 ommd 建立的檔案，或目錄本身是符號連結、屬於他人。
    pub others: bool,
}

/// 刪除前檢查；與 [`remove`] 使用相同的判斷。
pub fn inspect(sessions_dir: &Path, id: &str) -> io::Result<Contents> {
    let session_dir = sessions_dir.join(id);
    match fs::symlink_metadata(&session_dir) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Contents::default()),
        Err(e) => return Err(e),
        Ok(_) if !is_own_dir(&session_dir) => return Ok(Contents { removable: None, others: true }),
        Ok(_) => {}
    }
    let mut others = false;
    for entry in fs::read_dir(&session_dir)? {
        others |= entry?.file_name() != DIR_NAME;
    }
    let dir = session_dir.join(DIR_NAME);
    if !has_results(&session_dir) {
        return Ok(Contents { removable: None, others: others || fs::symlink_metadata(&dir).is_ok() });
    }
    let (mut own, mut unknown) = (0, 0);
    for entry in fs::read_dir(&dir)? {
        *(if is_removed(&entry?)? { &mut own } else { &mut unknown }) += 1;
    }
    let removable = (own > 0 || unknown == 0).then_some(dir);
    Ok(Contents { removable, others: others || unknown > 0 })
}

/// 刪除 `sessions_dir` 中一個 session 的存檔，回傳是否刪除了任何檔案或目錄。
pub fn remove(sessions_dir: &Path, id: &str) -> io::Result<bool> {
    remove_matching(sessions_dir, id, is_removed)
}

fn is_removed(entry: &DirEntry) -> io::Result<bool> {
    Ok(entry.file_type()?.is_symlink() || is_own_file(entry)?)
}

#[cfg(all(test, unix))]
mod tests;
