//! `--settings` 的行內 JSON（D-268）：每個行程各存一份只有自己能讀寫的檔案，結束時移除。
//!
//! 設定在會話中會重新讀取，子行程也經由 `OMMD_SETTINGS_FILE` 使用同一個檔案，因此使用者都持有
//! 共享鎖。被強制結束的行程留下的檔案，由下一次 [`store`] 清掉：取得獨佔鎖才移除。

use std::io;
use std::path::{Path, PathBuf};

const PREFIX: &str = "inline-";
const SUFFIX: &str = ".json";

/// `home` 下存放檔案的目錄；沙箱內一律唯讀。
pub fn dir_in(home: &Path) -> PathBuf {
    home.join(".local/state/ommd/settings")
}

fn dir() -> io::Result<PathBuf> {
    let home = dirs::home_dir().filter(|home| home.is_absolute());
    home.map(|home| dir_in(&home)).ok_or_else(|| io::Error::other("HOME is not set"))
}

/// 存下 `json` 並回傳檔案位置。每個行程只呼叫一次。
pub fn store(json: &str) -> io::Result<PathBuf> {
    let dir = dir()?;
    let located = |e: io::Error| io::Error::new(e.kind(), format!("{}: {e}", dir.display()));
    imp::prepare(&dir).map_err(located)?;
    imp::sweep(&dir);
    imp::create(&dir, json).map_err(located)
}

/// `path` 是 [`store`] 存的檔案；它的位置與使用者無關。
pub(crate) fn is_stored(path: &Path) -> bool {
    dir().is_ok_and(|dir| path.parent() == Some(&dir))
}

/// `OMMD_SETTINGS_FILE` 是上層行程存的檔案時，本行程結束前都不讓它被清掉。
pub fn hold_inherited() {
    let Some(file) = crate::env::lookup_env("OMMD_SETTINGS_FILE").map(PathBuf::from) else { return };
    if is_stored(&file) {
        imp::hold(&file);
    }
}

#[cfg(unix)]
mod imp {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::io::Write;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    use std::sync::OnceLock;

    /// 行程結束前持有鎖。
    static HELD: OnceLock<File> = OnceLock::new();
    static OWN: OnceLock<(PathBuf, u32)> = OnceLock::new();

    fn lock(file: &File, operation: libc::c_int) -> bool {
        // SAFETY: fd 在 `file` 存活期間有效。
        unsafe { libc::flock(file.as_raw_fd(), operation | libc::LOCK_NB) == 0 }
    }

    fn is_mine(meta: &std::fs::Metadata) -> bool {
        // SAFETY: geteuid 沒有前置條件。
        meta.uid() == unsafe { libc::geteuid() }
    }

    /// 建立目錄（0700）；是連結、不是目錄或屬於他人時不使用。
    pub fn prepare(dir: &Path) -> io::Result<()> {
        let usable = || dir.symlink_metadata().map(|meta| meta.is_dir() && is_mine(&meta));
        if !matches!(usable(), Err(e) if e.kind() == io::ErrorKind::NotFound) && !usable()? {
            return Err(io::Error::other("not a directory owned by the current user"));
        }
        crate::env::ensure_dir_700(dir)
    }

    pub fn create(dir: &Path, json: &str) -> io::Result<PathBuf> {
        for _ in 0..8 {
            // 以排他方式建立，權限 0600。
            let mut temp = tempfile::Builder::new().prefix(PREFIX).suffix(SUFFIX).tempfile_in(dir)?;
            temp.write_all(json.as_bytes())?;
            // 取得鎖之前，別的行程可能已把它當成遺留的檔案移除。
            if !lock(temp.as_file(), libc::LOCK_SH) || !is_at(temp.as_file(), temp.path()) {
                continue;
            }
            let (file, path) = temp.keep().map_err(|e| e.error)?;
            let _ = HELD.set(file);
            if OWN.set((path.clone(), std::process::id())).is_ok() {
                // SAFETY: `remove_own` 不會 panic，只使用靜態資料。
                unsafe { libc::atexit(remove_own) };
            }
            return Ok(path);
        }
        Err(io::Error::other("cannot lock the file"))
    }

    fn is_at(file: &File, path: &Path) -> bool {
        let (Ok(a), Ok(b)) = (file.metadata(), path.symlink_metadata()) else { return false };
        (a.dev(), a.ino()) == (b.dev(), b.ino())
    }

    /// 正常結束。fork 出的行程不移除；其他行程仍在使用時留給 [`sweep`]。
    extern "C" fn remove_own() {
        let (Some((path, pid)), Some(file)) = (OWN.get(), HELD.get()) else { return };
        if *pid == std::process::id() && lock(file, libc::LOCK_EX) {
            let _ = std::fs::remove_file(path);
        }
    }

    pub fn hold(path: &Path) {
        if let Some(file) = open(path).filter(|file| lock(file, libc::LOCK_SH)) {
            let _ = HELD.set(file);
        }
    }

    /// 不跟隨連結；遇到 FIFO 不等待。
    fn open(path: &Path) -> Option<File> {
        let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path).ok()?;
        file.metadata().is_ok_and(|meta| meta.is_file() && is_mine(&meta)).then_some(file)
    }

    /// 移除沒有行程使用的檔案。
    pub fn sweep(dir: &Path) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name();
            if !name.to_str().is_some_and(|name| name.starts_with(PREFIX) && name.ends_with(SUFFIX)) {
                continue;
            }
            if open(&entry.path()).is_some_and(|file| lock(&file, libc::LOCK_EX)) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(not(unix))]
mod imp {
    use super::*;

    pub fn prepare(dir: &Path) -> io::Result<()> {
        crate::env::ensure_dir_700(dir)
    }

    pub fn create(dir: &Path, json: &str) -> io::Result<PathBuf> {
        let mut temp = tempfile::Builder::new().prefix(PREFIX).suffix(SUFFIX).tempfile_in(dir)?;
        io::Write::write_all(&mut temp, json.as_bytes())?;
        Ok(temp.keep().map_err(|e| e.error)?.1)
    }

    pub fn hold(_: &Path) {}

    pub fn sweep(_: &Path) {}
}
