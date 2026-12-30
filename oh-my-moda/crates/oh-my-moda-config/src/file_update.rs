//! 改寫多個 ommd 行程共用的使用者檔案：`~/.ommd.json`、`~/.claude.json`、信任清單（SA-344）。
//!
//! 「讀取 → 修改 → 寫回」全程持有 [`lock`]，否則兩個行程會蓋掉彼此的更新。鎖的是檔案所在的目錄：
//! 檔案本身會被 rename 換掉，不能當鎖；另建鎖檔會在家目錄多留一個檔案。

use std::fs::{self, File, Permissions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::time::{Duration, Instant};

/// 等待其他行程寫完的上限；正常的寫入只需要幾毫秒。
const WAIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(10);
/// 檔案被不持鎖的程式（舊版 ommd、編輯器）改過時的嘗試次數。
const ATTEMPTS: usize = 5;

/// 持有期間，其他行程的 [`lock`] 會等待；drop 時釋放。
#[must_use]
#[derive(Debug)]
pub struct Lock {
    _dir: Option<File>,
}

/// 取得改寫 `path` 的鎖；`path` 是符號連結時以目標為準。逾時回 `TimedOut`。
/// 目錄不存在或檔案系統不支援鎖時，不鎖定直接繼續。同一個行程不可重複取得。
pub fn lock(path: &Path) -> io::Result<Lock> {
    lock_within(path, WAIT)
}

fn lock_within(path: &Path, wait: Duration) -> io::Result<Lock> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let dir = real.parent().filter(|dir| !dir.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let Ok(dir) = File::open(dir) else { return Ok(Lock { _dir: None }) };
    let deadline = Instant::now() + wait;
    loop {
        match dir.try_lock() {
            Ok(()) => return Ok(Lock { _dir: Some(dir) }),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => std::thread::sleep(POLL),
            Err(TryLockError::WouldBlock) => {
                let text = format!("{} is being updated by another process; try again later", path.display());
                return Err(io::Error::new(ErrorKind::TimedOut, text));
            }
            Err(TryLockError::Error(_)) => return Ok(Lock { _dir: None }),
        }
    }
}

/// 持鎖執行 `attempt`（讀取、修改、[`replace_if_unchanged`]）；回傳 `None` 代表檔案在期間被改過，重新執行。
pub fn locked<T>(path: &Path, mut attempt: impl FnMut() -> io::Result<Option<T>>) -> io::Result<T> {
    let _lock = lock(path)?;
    for _ in 0..ATTEMPTS {
        if let Some(done) = attempt()? {
            return Ok(done);
        }
    }
    let text = format!("{} keeps changing; exit the programs that use it and try again", path.display());
    Err(io::Error::new(ErrorKind::ResourceBusy, text))
}

/// `target` 的內容仍是 `old` 時，以同目錄的暫存檔換成 `new` 並回 `true`；已被改過時不寫入，回 `false`。
/// `permissions` 為 `None` 時只有擁有者可讀寫（0600）。失敗時 `target` 不變，也不留下暫存檔。
pub fn replace_if_unchanged(target: &Path, old: &[u8], new: &[u8], permissions: Option<Permissions>) -> io::Result<bool> {
    let dir = target.parent().ok_or(ErrorKind::InvalidInput)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?; // 建立時即為 0600
    tmp.write_all(new)?;
    if let Some(permissions) = permissions {
        tmp.as_file().set_permissions(permissions)?;
    }
    tmp.as_file().sync_all()?;
    if fs::read(target)? != old {
        return Ok(false);
    }
    tmp.persist(target).map_err(|e| e.error)?;
    Ok(true)
}

#[cfg(all(test, unix))]
mod tests;
