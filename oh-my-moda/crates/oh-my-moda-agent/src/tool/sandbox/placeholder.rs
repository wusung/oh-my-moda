//! 主機上的佔位檔與目錄：`bwrap` 只能掛載在存在的路徑上。
//!
//! 刪除主機上的檔案或目錄會讓其他沙箱在該處的掛載失效，所以每個持有者都取共享鎖（檔案與目錄皆然），
//! 能取得獨佔鎖的最後一個才刪除；同時執行的多個 ommd 也適用。
//! 檔案的內容是合法的空設定（JSON 與 YAML 皆是），或 git 能忽略的內容；異常結束而留下時，下一個沙箱命令會認出它並清除。
//! 目錄只有建立者（與 `GitDir` 的加入者）會在最後離開時刪除，其餘加入者只持鎖：寧可留下空目錄，也不刪別人的目錄。

use super::mount_check::open_real;
use std::fs::File;
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// 佔位的種類：內容與掛載方式由它決定。由 `Policy` 傳入，不由檔名判斷（使用者 `denyWrite` 的同名路徑不得被當成 git 位置）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    /// 既有佔位（JSON 設定）：沙箱內以 `/dev/null` 蓋住檔案。
    Json,
    /// git 的註解檔（`config`、`config.worktree`、`alternates`）：沙箱內自身唯讀。`/dev/null` 會讓 git 回 Permission denied。
    GitComment,
    /// git 的 `commondir`：`.` 加換行，git 會去掉結尾換行。沙箱內自身唯讀。
    GitCommonDir,
    /// git 的目錄（`hooks`、`worktrees`、`modules`）：空目錄。最後離開者可刪（對 git 沒有影響）。
    GitDir,
    /// 其他目錄（上層目錄）：只有建立者在最後離開時刪除。
    Dir,
}

/// 認得的檔案內容（JSON 佔位沿用既有的內容）。
const MARKS: [&[u8]; 3] = [b"{}\n \n  \n", b"# ommd sandbox placeholder (safe to delete)\n", b".\n\n"];
/// 任一種佔位內容的最大長度。
const MAX_MARK: u64 = 64;

impl Mark {
    /// 檔案的內容；目錄沒有內容。
    fn content(self) -> Option<&'static [u8]> {
        match self {
            Self::Json => Some(MARKS[0]),
            Self::GitComment => Some(MARKS[1]),
            Self::GitCommonDir => Some(MARKS[2]),
            Self::GitDir | Self::Dir => None,
        }
    }

    pub fn is_dir(self) -> bool {
        matches!(self, Self::GitDir | Self::Dir)
    }
}

pub(super) struct Placeholder {
    /// 經由 `_parent` 的路徑：上層之後被換成連結，也不會寫到或刪到別處。
    path: PathBuf,
    _parent: File,
    /// 持有的共享鎖（檔案與目錄都有）。
    lock: File,
    is_dir: bool,
    /// 最後一個離開時可以刪除。
    removable: bool,
}

fn flock(file: &File, operation: libc::c_int) -> io::Result<()> {
    loop {
        // SAFETY: fd 在 `file` 存活期間有效。
        if unsafe { libc::flock(file.as_raw_fd(), operation) } == 0 {
            return Ok(());
        }
        let e = io::Error::last_os_error();
        if e.kind() != ErrorKind::Interrupted {
            return Err(e);
        }
    }
}

/// `file` 仍是 `path` 上的同一個節點（檔案或目錄）。
fn same_node(file: &File, path: &Path) -> bool {
    match (file.metadata(), path.symlink_metadata()) {
        (Ok(open), Ok(now)) => (open.dev(), open.ino()) == (now.dev(), now.ino()),
        _ => false,
    }
}

/// `file` 仍是 `path` 上的佔位檔。
fn is_mark_at(mut file: &File, path: &Path) -> bool {
    let Ok(open) = file.metadata() else { return false };
    let mut content = Vec::new();
    same_node(file, path)
        && open.len() <= MAX_MARK
        && io::Seek::rewind(&mut file).is_ok()
        && file.read_to_end(&mut content).is_ok()
        && MARKS.contains(&content.as_slice())
}

/// 開啟 `path` 的上層目錄，並回傳經由它的路徑。途中有連結時回 `Interrupted`。
fn anchor(path: &Path) -> io::Result<(File, PathBuf)> {
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Err(ErrorKind::InvalidInput.into()) };
    let parent = open_real(parent)?;
    let path = Path::new("/proc/self/fd").join(parent.as_raw_fd().to_string()).join(name);
    Ok((parent, path))
}

/// 空目錄回 `Some(true)`，有東西回 `Some(false)`，不是目錄或不存在回 `None`。
fn empty_dir(path: &Path) -> Option<bool> {
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_dir() {
        return None;
    }
    Some(std::fs::read_dir(path).ok()?.next().is_none())
}

impl Placeholder {
    /// 建立佔位（目錄種類時為空目錄）。檔案出現時就已有內容並上鎖；目錄建立後立即上鎖。
    /// 已被別人搶先建立、或上鎖前已被換掉時回 `Interrupted`，由呼叫端重新判斷。
    pub fn create(path: &Path, mark: Mark) -> io::Result<Self> {
        let again = |e: io::Error| match e.kind() {
            ErrorKind::AlreadyExists | ErrorKind::NotFound => io::Error::from(ErrorKind::Interrupted),
            _ => e,
        };
        let (anchored, path) = anchor(path)?;
        if mark.is_dir() {
            std::fs::create_dir(&path).map_err(again)?;
            let lock = File::open(&path).map_err(|e| again(e))?;
            flock(&lock, libc::LOCK_SH)?;
            if !same_node(&lock, &path) {
                return Err(ErrorKind::Interrupted.into());
            }
            return Ok(Self { path, _parent: anchored, lock, is_dir: true, removable: true });
        }
        let content = mark.content().ok_or(ErrorKind::InvalidInput)?;
        let parent = path.parent().unwrap_or(Path::new("/"));
        let mut temp = tempfile::Builder::new().prefix(".ommd-sandbox-").tempfile_in(parent).map_err(again)?;
        temp.write_all(content)?;
        flock(temp.as_file(), libc::LOCK_SH)?;
        let file = temp.persist_noclobber(&path).map_err(|e| again(e.error))?;
        Ok(Self { path, _parent: anchored, lock: file, is_dir: false, removable: true })
    }

    /// `path` 是別的沙箱（或異常結束的 ommd）的佔位檔時一起持有；一般檔案回 `None`。
    pub fn join(path: &Path) -> io::Result<Option<Self>> {
        let (anchored, path) = anchor(path)?;
        let len = path.symlink_metadata().map(|m| m.len());
        if !matches!(len, Ok(n) if n <= MAX_MARK) {
            return Ok(None);
        }
        let Ok(file) = File::open(&path) else { return Ok(None) };
        if !is_mark_at(&file, &path) {
            return Ok(None);
        }
        flock(&file, libc::LOCK_SH)?;
        // 等鎖的期間可能已被刪除。
        if !is_mark_at(&file, &path) {
            return Err(ErrorKind::Interrupted.into());
        }
        Ok(Some(Self { path, _parent: anchored, lock: file, is_dir: false, removable: true }))
    }

    /// `path` 是空目錄時一起持有（任何沙箱建立的或使用者自己的）。有東西、不是目錄、不存在時回 `None`。
    /// `removable` 為 `false` 時只持鎖，最後離開也不刪（使用者自己的目錄，或非 `GitDir` 的他人建立的目錄）。
    pub fn join_dir(path: &Path, removable: bool) -> io::Result<Option<Self>> {
        let (anchored, path) = anchor(path)?;
        if empty_dir(&path) != Some(true) {
            return Ok(None);
        }
        let lock = File::open(&path).map_err(|_| io::Error::from(ErrorKind::Interrupted))?;
        flock(&lock, libc::LOCK_SH)?;
        // 等鎖的期間可能已被刪除、換掉或放入東西。
        if !same_node(&lock, &path) || empty_dir(&path) != Some(true) {
            return Err(ErrorKind::Interrupted.into());
        }
        Ok(Some(Self { path, _parent: anchored, lock, is_dir: true, removable }))
    }

    pub fn is_dir(&self) -> bool {
        self.is_dir
    }

    /// 沒有其他沙箱使用時刪除。被改成真正內容的檔案、已有東西的目錄都保留。
    pub fn release(self) {
        if !self.removable || flock(&self.lock, libc::LOCK_EX | libc::LOCK_NB).is_err() {
            return;
        }
        let _ = if self.is_dir {
            std::fs::remove_dir(&self.path)
        } else if is_mark_at(&self.lock, &self.path) {
            std::fs::remove_file(&self.path)
        } else {
            Ok(())
        };
    }
}

#[cfg(test)]
mod tests;
