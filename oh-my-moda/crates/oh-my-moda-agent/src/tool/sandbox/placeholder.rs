//! 主機上的佔位檔與目錄：`bwrap` 只能掛載在存在的路徑上。
//!
//! 刪除主機上的檔案或目錄會讓其他沙箱在該處的掛載失效，所以每個持有者都取共享鎖（檔案與目錄皆然），
//! 能取得獨佔鎖的最後一個才刪除；同時執行的多個 ommd 也適用。
//! 檔案的內容是合法的空設定（JSON 與 YAML 皆是），或 git 能忽略的內容；異常結束而留下時，下一個沙箱命令會認出它並清除。
//! 目錄只有建立者在最後離開時刪除；加入者若目錄有 ommd 標記（由建立者設定）且是最後離開，也可刪除。
//! 使用者自己的空目錄無標記，永不刪除：寧可留下空目錄，也不刪別人的目錄。

use super::mount_check::open_real;
use std::ffi::CStr;
use std::fs::File;
use std::io::{self, ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// 佔位的種類：內容與掛載方式由它決定。由 `Policy` 傳入，不由檔名判斷（使用者 `denyWrite` 的同名路徑不得被當成 git 位置）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    /// 既有佔位（JSON 設定）：沙箱內以 `/dev/null` 蓋住檔案。不可用於 shell 啟動檔（bash 會回 `{}: command not found`）。
    Json,
    /// git 的註解檔（`config`、`config.worktree`、`alternates`）：沙箱內自身唯讀。`/dev/null` 會讓 git 回 Permission denied。
    /// 也用於絕大部分 shell 啟動檔（`.bashrc`、`.profile`、`.zshrc`…）：內容為 `# ommd sandbox placeholder (safe to delete)`，
    /// 被 shell 忽略，不會干擾登入腳本。
    GitComment,
    /// git 的 `commondir`：`.` 加換行，git 會去掉結尾換行。沙箱內自身唯讀。
    GitCommonDir,
    /// `.bash_login`：沙箱內自身唯讀，內容為註解行與 `if [ -r ~/.profile ];then . ~/.profile;fi`，
    /// 讓 bash login shell 繼續 source `~/.profile`（空檔或單一註解會導致 `.profile` 被跳過）。
    BashLogin,
    /// `.bash_profile`：沙箱內自身唯讀，內容為註解行與
    /// `if [ -r ~/.bash_login ];then . ~/.bash_login;elif [ -r ~/.profile ];then . ~/.profile;fi`，
    /// 讓 bash login shell 繼續 source `~/.bash_login` 或 `~/.profile`。
    BashProfile,
    /// git 的目錄（`hooks`、`worktrees`、`modules`）：空目錄。建立者在最後離開時刪除；加入者若目錄有 ommd 標記且是最後離開，也可刪除。
    GitDir,
    /// 其他目錄（上層目錄，例如 `~/.config`、`~/.config/fish`）：空目錄。沙箱內自身唯讀，命令執行期間其中不能寫。
    Dir,
}

/// 認得的檔案內容（JSON 佔位沿用既有的內容）。
const MARKS: [&[u8]; 5] = [
    b"{}\n \n  \n",
    b"# ommd sandbox placeholder (safe to delete)\n",
    b".\n\n",
    b"# ommd sandbox placeholder (safe to delete)\nif [ -r ~/.profile ];then . ~/.profile;fi\n",
    b"# ommd sandbox placeholder (safe to delete)\nif [ -r ~/.bash_login ];then . ~/.bash_login;elif [ -r ~/.profile ];then . ~/.profile;fi\n",
];
/// 任一種佔位內容的最大長度（BashLogin/BashProfile 內容超過 64 位元組）。
const MAX_MARK: u64 = 256;
/// 在建立者建立的目錄 fd 上設定的 xattr：標記此目錄由 ommd 建立，可在最後離開時刪除。
const XATTR_NAME: &CStr = c"user.ommd.sandbox";
const XATTR_VALUE: &[u8] = b"1";

impl Mark {
    /// 檔案的內容；目錄沒有內容。
    fn content(self) -> Option<&'static [u8]> {
        match self {
            Self::Json => Some(MARKS[0]),
            Self::GitComment => Some(MARKS[1]),
            Self::GitCommonDir => Some(MARKS[2]),
            Self::BashLogin => Some(MARKS[3]),
            Self::BashProfile => Some(MARKS[4]),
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
    /// 自己建立的佔位才可在最後離開時刪除：目錄的建立者 creator=true，加入者（join_dir）creator=false；
    /// 檔案的 create/join 均為 creator=true。目錄刪除條件為 creator 或 fd 上有 xattr 標記。
    creator: bool,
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

/// 在目錄 fd 上設定 `user.ommd.sandbox` 標記；檔案系統不支援時靜默忽略。
fn set_mark(file: &File) {
    let _ = unsafe {
        libc::fsetxattr(
            file.as_raw_fd(),
            XATTR_NAME.as_ptr(),
            XATTR_VALUE.as_ptr() as *const libc::c_void,
            XATTR_VALUE.len(),
            0,
        )
    };
}

/// 目錄 fd 上是否已有 `user.ommd.sandbox` 標記。
fn has_mark(file: &File) -> bool {
    use std::ptr::null_mut;
    unsafe {
        libc::fgetxattr(
            file.as_raw_fd(),
            XATTR_NAME.as_ptr(),
            null_mut(),
            0,
        ) >= 0
    }
}

/// 從目錄 fd 移除 `user.ommd.sandbox` 標記。
fn remove_mark(file: &File) {
    let _ = unsafe {
        libc::fremovexattr(
            file.as_raw_fd(),
            XATTR_NAME.as_ptr(),
        )
    };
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
            set_mark(&lock); // 只有建立者標記；檔案系統不支援時忽略，行為不變
            return Ok(Self {
                path,
                _parent: anchored,
                lock,
                is_dir: true,
                creator: true,
            });
        }
        let content = mark.content().ok_or(ErrorKind::InvalidInput)?;
        let parent = path.parent().unwrap_or(Path::new("/"));
        let mut temp = tempfile::Builder::new().prefix(".ommd-sandbox-").tempfile_in(parent).map_err(again)?;
        temp.write_all(content)?;
        flock(temp.as_file(), libc::LOCK_SH)?;
        let file = temp.persist_noclobber(&path).map_err(|e| again(e.error))?;
        Ok(Self { path, _parent: anchored, lock: file, is_dir: false, creator: true })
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
        Ok(Some(Self { path, _parent: anchored, lock: file, is_dir: false, creator: true }))
    }

    /// `path` 是目錄時一起持有。`wanted` 決定是否持有：不符合、不是目錄或沒有權限時回 `None`。
    /// 上鎖後再檢查 `same_node` 與 `wanted`，不符時回 `Interrupted`（呼叫端已有重試）。
    fn hold_dir(path: &Path, wanted: fn(&File, &Path) -> bool) -> io::Result<Option<Self>> {
        let (anchored, path) = match anchor(path) {
            Ok(r) => r,
            Err(e) if e.kind() == ErrorKind::InvalidInput => return Ok(None), // 到了根目錄，不再往上
            Err(e) => return Err(e),
        };
        if !path.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            return Ok(None);
        }
        let lock = match File::open(&path) {
            Ok(lock) => lock,
            Err(e) if e.kind() == ErrorKind::PermissionDenied => return Ok(None),
            Err(_) => return Err(ErrorKind::Interrupted.into()),
        };
        if !wanted(&lock, &path) {
            return Ok(None);
        }
        flock(&lock, libc::LOCK_SH)?;
        if !same_node(&lock, &path) || !wanted(&lock, &path) {
            return Err(ErrorKind::Interrupted.into());
        }
        Ok(Some(Self { path, _parent: anchored, lock, is_dir: true, creator: false }))
    }

    /// `path` 是空目錄時一起持有（任何沙箱建立的或使用者自己的）。有東西、不是目錄、不存在時回 `None`。
    /// 加入者只持鎖，可在最後離開且目錄有 ommd 標記時刪除（使用者自己的空目錄無標記，永不刪）。
    pub fn join_dir(path: &Path) -> io::Result<Option<Self>> {
        Self::hold_dir(path, |_, path| empty_dir(path) == Some(true))
    }

    pub fn is_dir(&self) -> bool {
        self.is_dir
    }

    /// 沒有其他沙箱使用時刪除。目錄的條件全部成立才呼叫 `remove_dir`：
    /// 取得獨佔鎖、same_node、且（自己是建立者或 fd 上有 xattr 標記）。
    /// `remove_dir` 只刪空目錄；有內容而失敗時移除標記，之後不再當 ommd 目錄。
    /// 不刪除時明確 `LOCK_UN`（由 `Drop` 執行），不刪除使用者原有的空目錄。
    pub fn release(self) {
        if self.is_dir {
            if flock(&self.lock, libc::LOCK_EX | libc::LOCK_NB).is_err() {
                return;
            }
            if !same_node(&self.lock, &self.path) {
                return;
            }
            if !self.creator && !has_mark(&self.lock) {
                return;
            }
            match std::fs::remove_dir(&self.path) {
                Ok(()) => return,
                Err(e) if e.kind() == ErrorKind::DirectoryNotEmpty => {
                    remove_mark(&self.lock); // 有使用者內容，移除標記，不再當 ommd 目錄
                    return;
                }
                Err(_) => return,
            }
        }
        // 檔案：最後一個持有者刪除（保持既有行為）。
        if flock(&self.lock, libc::LOCK_EX | libc::LOCK_NB).is_err() {
            return;
        }
        let _ = if is_mark_at(&self.lock, &self.path) {
            std::fs::remove_file(&self.path)
        } else {
            Ok(())
        };
    }

    /// 從 `path` 的上層往上，只要該目錄有標記或是空的就取得共享鎖並持有，
    /// 遇到第一個不符合的就停。回傳順序由外到內。上鎖後再檢查 `same_node`。
    /// 沒有權限開啟時停止往上，不可讓命令失敗。
    pub fn hold_parents(path: &Path) -> io::Result<Vec<Self>> {
        let mut held = Vec::new();
        for parent in path.ancestors().skip(1) {
            match Self::hold_dir(parent, |dir, path| has_mark(dir) || empty_dir(path) == Some(true)) {
                Ok(Some(placeholder)) => held.push(placeholder),
                Err(e) if e.kind() == ErrorKind::Interrupted => return Err(e),
                // 不符合、到了根目錄或沒有權限：不再往上，命令照常執行。
                Ok(None) | Err(_) => break,
            }
        }
        held.reverse();
        Ok(held)
    }
}

impl Drop for Placeholder {
    fn drop(&mut self) {
        // 明確解鎖，不可只靠關閉 fd（子行程在 exec 前可能短暫共用 fd 與鎖）。
        let _ = flock(&self.lock, libc::LOCK_UN);
    }
}

#[cfg(test)]
mod tests;
