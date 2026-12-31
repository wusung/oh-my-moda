//! `ommd purge` 刪除一個 session 的存檔（REQ-069 FR-069-17）。
//!
//! 與保留期清理相同，只刪 ommd 建立的檔案；另外移除 `tool-results` 內的符號連結，只刪連結本身，
//! 不動目標（AC-069-18）。其他內容保留，由呼叫端列出。

use super::{DIR_NAME, SUBAGENTS_DIR_NAME, has_own_data, is_own_file, remove_session_results};
use crate::scratchpad::is_own_dir;
use std::fs::{self, DirEntry};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// `<sessions 目錄>/<id>/` 的內容。
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Contents {
    /// 可刪除的目錄位置（`tool-results` 和/或 `subagents`）。
    pub removable: Vec<PathBuf>,
    /// 有不會刪除的內容：不是 ommd 建立的檔案，或目錄本身是符號連結、屬於他人。
    pub others: bool,
}

/// 刪除前檢查；與 [`remove`] 使用相同的判斷。對 `tool-results` 與 `subagents` 兩個目錄各自判斷。
pub fn inspect(sessions_dir: &Path, id: &str) -> io::Result<Contents> {
    let session_dir = sessions_dir.join(id);
    match fs::symlink_metadata(&session_dir) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Contents::default()),
        Err(e) => return Err(e),
        Ok(_) if !is_own_dir(&session_dir) => return Ok(Contents { removable: Vec::new(), others: true }),
        Ok(_) => {}
    }
    let mut others = false;
    for entry in fs::read_dir(&session_dir)? {
        let name = entry?.file_name();
        if name != DIR_NAME && name != SUBAGENTS_DIR_NAME {
            others = true;
        }
    }
    let mut removable = Vec::new();
    for dir_name in [DIR_NAME, SUBAGENTS_DIR_NAME] {
        let dir = session_dir.join(dir_name);
        let Ok(meta) = fs::symlink_metadata(&dir) else { continue };
        if !meta.is_dir() || !is_own_dir(&dir) {
            if meta.is_dir() {
                others = true;
            }
            continue;
        }
        let matches: &dyn Fn(&fs::DirEntry) -> io::Result<bool> = if dir_name == DIR_NAME {
            &is_own_file
        } else {
            &crate::subagent::transcript::is_own_subagent_file
        };
        let (mut own, mut unknown) = (0, 0);
        for entry in fs::read_dir(&dir)? {
            *(if matches(&entry?)? { &mut own } else { &mut unknown }) += 1;
        }
        if unknown == 0 {
            removable.push(dir);
        }
        others = others || unknown > 0;
    }
    Ok(Contents { removable, others })
}

/// 刪除 `sessions_dir` 中一個 session 的存檔，回傳是否刪除了任何檔案或目錄。
pub fn remove(sessions_dir: &Path, id: &str) -> io::Result<bool> {
    remove_session_results(sessions_dir, id)
}

fn is_removed(entry: &DirEntry) -> io::Result<bool> {
    Ok(entry.file_type()?.is_symlink() || is_own_file(entry)?)
}

/// 清理單一目錄（`tool-results` 或 `subagents`）：刪除 ommd 建立的檔案，目錄已空則移除目錄。
/// 供 CLI `ommd purge` 對兩個目錄各自呼叫一次（REQ-310 批次 5b 第 14 點）。
pub fn clear_session_dir(dir: &Path, is_subagent_dir: bool) -> io::Result<bool> {
    let matches: &dyn Fn(&fs::DirEntry) -> io::Result<bool> = if is_subagent_dir {
        &crate::subagent::transcript::is_own_subagent_file
    } else {
        &super::is_own_file
    };
    super::clear_dir(dir, matches)
}

#[cfg(all(test, unix))]
mod tests;
