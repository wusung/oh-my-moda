//! `ommd purge` 刪除一個 session 的存檔（REQ-069 FR-069-17）。
//!
//! 與保留期清理相同，只刪 ommd 建立的檔案；另外移除 `tool-results` 與 `subagents` 內的符號連結，只刪連結本身，
//! 不動目標（AC-069-18）。其他內容保留，由呼叫端列出。

use super::{IsOwn, OWN_DIRS, clear_dir, remove_if_empty};
use crate::scratchpad::is_own_dir;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// `<sessions 目錄>/<id>/` 的內容。
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Contents {
    /// `tool-results` 與 `subagents` 中，有東西可刪除的目錄。
    pub removable: Vec<PathBuf>,
    /// 有不會刪除的內容：不是 ommd 建立的檔案，或目錄本身是符號連結、屬於他人。
    pub others: bool,
}

/// 刪除前檢查；與 [`remove`] 使用相同的判斷。
pub fn inspect(sessions_dir: &Path, id: &str) -> io::Result<Contents> {
    let session_dir = sessions_dir.join(id);
    match fs::symlink_metadata(&session_dir) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Contents::default()),
        Err(e) => return Err(e),
        Ok(_) if !is_own_dir(&session_dir) => return Ok(Contents { removable: Vec::new(), others: true }),
        Ok(_) => {}
    }
    let mut contents = Contents::default();
    for entry in fs::read_dir(&session_dir)? {
        let name = entry?.file_name();
        contents.others |= !OWN_DIRS.iter().any(|(own, _)| name == *own);
    }
    for (name, is_own) in OWN_DIRS {
        let dir = session_dir.join(name);
        if !is_own_dir(&dir) {
            contents.others |= fs::symlink_metadata(&dir).is_ok();
            continue;
        }
        let (mut own, mut unknown) = (0, 0);
        for entry in fs::read_dir(&dir)? {
            *(if is_removed(&entry?, is_own)? { &mut own } else { &mut unknown }) += 1;
        }
        contents.others |= unknown > 0;
        if own > 0 || unknown == 0 {
            contents.removable.push(dir);
        }
    }
    Ok(contents)
}

/// 刪除 [`inspect`] 列出的一個目錄（`<id>/tool-results` 或 `<id>/subagents`）中的存檔，之後移除已空的目錄與 `<id>`。
/// 回傳是否刪除了任何檔案或目錄。
pub fn remove(dir: &Path) -> io::Result<bool> {
    let own = OWN_DIRS.iter().find(|(name, _)| dir.file_name().is_some_and(|n| n == *name));
    let (Some((_, is_own)), Some(session_dir)) = (own, dir.parent()) else {
        return Err(io::Error::other("not a directory of saved session data"));
    };
    if !is_own_dir(session_dir) {
        return Ok(false);
    }
    let removed = clear_dir(dir, |entry| is_removed(entry, *is_own))?;
    Ok(remove_if_empty(session_dir)? || removed)
}

fn is_removed(entry: &DirEntry, is_own: IsOwn) -> io::Result<bool> {
    Ok(entry.file_type()?.is_symlink() || is_own(entry)?)
}

#[cfg(all(test, unix))]
mod tests;
