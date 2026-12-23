//! 把被命令換掉的符號連結還原（FR-073-22）。

use oh_my_moda_config::permission::resolve::resolve_path;
use std::io::{self, ErrorKind};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

/// 還原了一個連結。
#[derive(Debug, PartialEq)]
pub(super) struct Restored {
    pub link: PathBuf,
    /// 命令換上的檔案或目錄移到的位置；只是另一個連結時沒有內容可留。
    pub moved: Option<PathBuf>,
}

/// 確認 `link` 指向 `target`，不同就還原；`target` 為 `None` 時移除連結。換上的內容移到 `keep`。
///
/// 呼叫端要先處理上層：上層若已不在原處（例如專案被刪除或搬走），就沒有東西可還原。
pub(super) fn restore(link: &Path, target: Option<&Path>, keep: &Path) -> io::Result<Option<Restored>> {
    let Some(parent) = link.parent().filter(|p| p.is_dir() && resolve_path(p, Path::new("/")).as_deref() == Some(p)) else {
        return Ok(None);
    };
    let now = std::fs::read_link(link);
    let restored = |moved| Ok(Some(Restored { link: link.to_path_buf(), moved }));
    match (target, now) {
        (None, Ok(_)) => {
            std::fs::remove_file(link)?;
            restored(None)
        }
        (None, Err(_)) => Ok(None),
        (Some(target), Ok(now)) if now == target => Ok(None),
        (Some(target), Ok(_)) => {
            // 直接蓋過，途中不會有連結不存在的時候。
            let temp = parent.join(format!(".ommd-sandbox-{}", uuid::Uuid::new_v4()));
            symlink(target, &temp)?;
            std::fs::rename(&temp, link).inspect_err(|_| drop(std::fs::remove_file(&temp)))?;
            restored(None)
        }
        (Some(target), Err(_)) => {
            let moved = set_aside(link, keep)?;
            symlink(target, link)?;
            restored(moved)
        }
    }
}

/// 移走 `path`；不存在時回 `None`。
fn set_aside(path: &Path, keep: &Path) -> io::Result<Option<PathBuf>> {
    if matches!(path.symlink_metadata(), Err(e) if e.kind() == ErrorKind::NotFound) {
        return Ok(None);
    }
    let id = uuid::Uuid::new_v4();
    let name = path.file_name().unwrap_or_default();
    let mut kept = std::ffi::OsString::from(format!("{id}-"));
    kept.push(name);
    let kept = keep.join(kept);
    if oh_my_moda_config::env::ensure_dir_700(keep).and_then(|()| std::fs::rename(path, &kept)).is_ok() {
        return Ok(Some(kept));
    }
    // 不同檔案系統，或沒有寫入權限的目錄：改名後不是 ommd 會載入的檔名。
    let mut beside = name.to_os_string();
    beside.push(format!(".sandbox-{id}"));
    let beside = path.with_file_name(beside);
    std::fs::rename(path, &beside)?;
    Ok(Some(beside))
}

#[cfg(test)]
mod tests;
