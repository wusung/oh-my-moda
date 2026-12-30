//! 從信任清單移除資料夾（`ommd purge`；REQ-069 FR-069-16 (b)）。
//!
//! 只處理絕對路徑的行；註解、空行與其他行原樣保留。

use super::{TrustLevel, level_in_list, line_path, list_path};
use crate::{file_update, link_registry};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// 清單列出的資料夾，照檔案中的寫法。清單不存在時為空；無法讀取時回錯誤。
pub fn folders(home: &Path) -> io::Result<Vec<PathBuf>> {
    let text = read(home)?.unwrap_or_default();
    Ok(text.split_inclusive(|b| *b == b'\n').filter_map(folder).collect())
}

/// 移除 `remove` 選中的行，回傳移除的行數。檔案是符號連結時更新目標，權限設為 0600。
pub fn forget(home: &Path, remove: impl Fn(&Path) -> bool) -> io::Result<usize> {
    let path = list_path(home);
    file_update::locked(&path, || {
        let Some(text) = read(home)? else { return Ok(Some(0)) };
        let (kept, removed) = without(&text, &remove);
        if removed == 0 {
            return Ok(Some(0));
        }
        let target = link_registry::canonicalize(&path)?;
        Ok(file_update::replace_if_unchanged(&target, &text, &kept, None)?.then_some(removed))
    })
}

/// 移除 `remove` 選中的行之後，`dir` 是否仍受其他行（上層資料夾、主 checkout）信任。
pub fn trusted_without(home: &Path, dir: &Path, remove: impl Fn(&Path) -> bool) -> bool {
    let Ok(Some(text)) = read(home) else { return false };
    let Ok(dir) = dir.canonicalize() else { return false };
    level_in_list(home, &without(&text, &remove).0, &dir) != TrustLevel::Untrusted
}

fn read(home: &Path) -> io::Result<Option<Vec<u8>>> {
    match link_registry::read(&list_path(home)) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        text => text.map(Some),
    }
}

fn without(text: &[u8], remove: &impl Fn(&Path) -> bool) -> (Vec<u8>, usize) {
    let (mut kept, mut removed) = (Vec::with_capacity(text.len()), 0);
    for line in text.split_inclusive(|b| *b == b'\n') {
        if folder(line).is_some_and(|path| remove(&path)) {
            removed += 1;
        } else {
            kept.extend_from_slice(line);
        }
    }
    (kept, removed)
}

/// 一行（可含行尾換行）所列的資料夾。
fn folder(line: &[u8]) -> Option<PathBuf> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    line_path(line).filter(|path| path.is_absolute())
}

#[cfg(all(test, unix))]
mod tests;
