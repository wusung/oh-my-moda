//! 主機上的佔位檔：`bwrap` 只能掛載在存在的路徑上。
//!
//! 刪除主機上的檔案會讓其他沙箱在該處的掛載失效，所以每個使用者持有共享鎖，
//! 最後一個離開的（取得獨佔鎖）才刪除；同時執行的多個 ommd 也適用。
//! 內容是合法的空設定（JSON 與 YAML 皆是），ommd 異常結束而留下時不影響下次啟動，
//! 下一個沙箱命令會認出它並清除。

use super::mount_check::open_real;
use std::fs::File;
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// 既有佔位（JSON 設定）：沙箱內以 `/dev/null` 蓋住。
pub(super) const MARK_JSON: &[u8] = b"{}\n \n  \n";
/// git 的註解檔（`config`、`config.worktree`、`alternates`）：沙箱內以自身唯讀掛載，`/dev/null` 會讓 git 回 Permission denied。
pub(super) const MARK_GIT_COMMENT: &[u8] = b"# sa353 placeholder\n";
/// git 的 `commondir`：`.` 加換行，git 會去掉結尾換行。
pub(super) const MARK_GIT_COMMONDIR: &[u8] = b".\n\n";
const MARKS: [&[u8]; 3] = [MARK_JSON, MARK_GIT_COMMENT, MARK_GIT_COMMONDIR];
/// 任一種佔位內容的最大長度。
const MAX_MARK: u64 = 64;

pub(super) struct Placeholder {
    /// 經由 `_parent` 的路徑：上層之後被換成連結，也不會寫到或刪到別處。
    path: PathBuf,
    _parent: File,
    /// 目錄沒有鎖：`rmdir` 只刪除空目錄。
    file: Option<File>,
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

/// `file` 仍是 `path` 上的佔位檔。
fn is_mark_at(mut file: &File, path: &Path) -> bool {
    let (Ok(open), Ok(now)) = (file.metadata(), path.symlink_metadata()) else { return false };
    let mut content = Vec::new();
    (open.dev(), open.ino()) == (now.dev(), now.ino())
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

impl Placeholder {
    /// 建立 JSON 佔位檔（`dir` 時為空目錄）。
    pub fn create(path: &Path, dir: bool) -> io::Result<Self> {
        Self::create_with(path, dir, MARK_JSON)
    }

    /// 建立佔位檔，內容為 `mark`（`dir` 時忽略）。檔案出現時就已有內容並上鎖。
    /// 已被別人搶先建立時回 `Interrupted`，由呼叫端重新判斷。
    pub fn create_with(path: &Path, dir: bool, mark: &[u8]) -> io::Result<Self> {
        let again = |e: io::Error| match e.kind() {
            ErrorKind::AlreadyExists | ErrorKind::NotFound => io::Error::from(ErrorKind::Interrupted),
            _ => e,
        };
        let (anchored, path) = anchor(path)?;
        if dir {
            std::fs::create_dir(&path).map_err(again)?;
            return Ok(Self { path, _parent: anchored, file: None });
        }
        let parent = path.parent().unwrap_or(Path::new("/"));
        let mut temp = tempfile::Builder::new().prefix(".ommd-sandbox-").tempfile_in(parent).map_err(again)?;
        temp.write_all(mark)?;
        flock(temp.as_file(), libc::LOCK_SH)?;
        let file = temp.persist_noclobber(&path).map_err(|e| again(e.error))?;
        Ok(Self { path, _parent: anchored, file: Some(file) })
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
        Ok(Some(Self { path, _parent: anchored, file: Some(file) }))
    }

    pub fn is_dir(&self) -> bool {
        self.file.is_none()
    }

    /// 沒有其他沙箱使用時刪除。被改成真正內容的檔案、已有東西的目錄都保留。
    pub fn release(self) {
        let _ = match &self.file {
            None => std::fs::remove_dir(&self.path),
            Some(file) if flock(file, libc::LOCK_EX | libc::LOCK_NB).is_ok() && is_mark_at(file, &self.path) => std::fs::remove_file(&self.path),
            Some(_) => Ok(()),
        };
    }
}

#[cfg(test)]
mod tests;
