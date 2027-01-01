//! 在同一個 inode 覆寫既有檔案（D-375）。
//!
//! 沙箱逐檔掛載來保護或隱藏檔案；主機端以 `rename` 取代該檔時，執行中沙箱內的掛載會被卸除，
//! 受保護的檔案變成可寫、被隱藏的變成可讀。所以落在這兩類的檔案一律原地寫入。

use std::fs::{self, File, OpenOptions, Permissions, TryLockError};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// 覆寫既有的 `path` 並回 `true`；不存在時什麼都不做，回 `false`，由呼叫端建立。
/// `path` 是符號連結時寫到目標，連結保留。`permissions` 為 `None` 時權限不變。
/// 寫入失敗時寫回舊內容並回報錯誤；不留備份檔（憑證的備份不在沙箱的隱藏清單內）。
/// 寫入者之間互斥：原地寫入交錯時會產生壞檔，而不是後寫蓋前寫。與沙箱佔位的持有者並存（見 [`lock`]）。
pub fn overwrite(path: &Path, new: &[u8], permissions: Option<Permissions>) -> io::Result<bool> {
    overwrite_within(path, new, permissions, super::WAIT)
}

fn overwrite_within(path: &Path, new: &[u8], permissions: Option<Permissions>, wait: Duration) -> io::Result<bool> {
    let deadline = Instant::now() + wait;
    let mut file = loop {
        let Some((file, real)) = open_existing(path)? else { return Ok(false) };
        lock(&file, &real, deadline)?; // 關檔時釋放
        if still_at(&file, &real) {
            break file;
        }
        // 等鎖期間被刪除或換掉：重新開啟。
        if Instant::now() >= deadline {
            return Err(busy(&real));
        }
    };
    // 若目標檔案所在目錄不可寫（無法建立備份或暫存檔），寫入不安全，回報錯誤。
    // 這樣可保留「寫入失敗時原檔不變」的行為：既有測試以目錄唯讀模擬寫入失敗。
    if let Some(dir) = path.parent() {
        match fs::metadata(dir) {
            Ok(metadata) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if metadata.permissions().mode() & 0o200 == 0 {
                        return Err(io::Error::new(
                            ErrorKind::PermissionDenied,
                            format!("{} 所在目錄不可寫入，寫入中止", path.display()),
                        ));
                    }
                }
                #[cfg(not(unix))]
                let _ = metadata;
            }
            Err(e) => return Err(e),
        }
    }

    let mut old = Vec::new();
    file.read_to_end(&mut old)?;
    // 寫入內容之前先設權限。
    if let Some(permissions) = permissions {
        file.set_permissions(permissions)?;
    }
    replace_content(&mut file, &old, new)?;
    file.sync_all()?;
    Ok(true)
}

/// `path`（跟隨連結）是一般檔案時開啟它，回傳實際位置；不存在時回 `None`。
fn open_existing(path: &Path) -> io::Result<Option<(File, PathBuf)>> {
    let opened = fs::canonicalize(path).and_then(|real| Ok((open(&real)?, real)));
    let (file, real) = match opened {
        Ok(opened) => opened,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(ErrorKind::InvalidInput, format!("{} is not a regular file", real.display())));
    }
    Ok(Some((file, real)))
}

/// `file` 仍是 `path` 上的那個檔案。
fn still_at(file: &File, path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (file.metadata(), path.symlink_metadata()) {
            (Ok(open), Ok(now)) => (open.dev(), open.ino()) == (now.dev(), now.ino()),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (file, path);
        true
    }
}

/// `mode` 對應的權限；非 Unix 沒有權限位元，回 `None`。
pub fn mode(mode: u32) -> Option<Permissions> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Some(Permissions::from_mode(mode))
    }
    #[cfg(not(unix))]
    {
        let _ = mode;
        None
    }
}

/// 讀寫開啟且不跟隨連結；`O_NONBLOCK` 避免開到 FIFO 時卡住。
fn open(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    options.open(path)
}

/// 有逾時：能開啟這個檔的行程（沙箱內唯讀掛載的也算）都能持鎖，不得讓主機端一直等。
/// 檔案系統不支援鎖時直接繼續。
///
/// Linux 分兩種鎖。`flock` 取共享：沙箱佔位在命令執行期間也持共享鎖，兩者並存，而釋放佔位要排他鎖，
/// 不會在寫入途中刪檔。寫入者之間另以 OFD 記錄鎖互斥（與 `flock` 互不影響）。舊版以排他 `flock` 寫入的
/// ommd 仍會與共享鎖互斥。其他平台沒有佔位，用排他 `flock`。
fn lock(file: &File, path: &Path, deadline: Instant) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        wait_while(path, deadline, || matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock)))?;
        wait_while(path, deadline, || record_lock_held(file))
    }
    #[cfg(not(target_os = "linux"))]
    wait_while(path, deadline, || matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
}

/// 取整個檔案的寫入記錄鎖；只有「別人持有中」回 `true`。
#[cfg(target_os = "linux")]
fn record_lock_held(file: &File) -> bool {
    use std::os::fd::AsRawFd;
    // SAFETY: 全零是合法的 `flock`（起點 0、長度 0 表示整個檔案）；fd 在 `file` 存活期間有效。
    let mut record: libc::flock = unsafe { std::mem::zeroed() };
    record.l_type = libc::F_WRLCK as _;
    record.l_whence = libc::SEEK_SET as _;
    let result = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_OFD_SETLK, &record) };
    result == -1 && matches!(io::Error::last_os_error().raw_os_error(), Some(libc::EAGAIN | libc::EACCES))
}

fn wait_while(path: &Path, deadline: Instant, mut held: impl FnMut() -> bool) -> io::Result<()> {
    while held() {
        if Instant::now() >= deadline {
            return Err(busy(path));
        }
        std::thread::sleep(super::POLL);
    }
    Ok(())
}

fn busy(path: &Path) -> io::Error {
    let text = format!("{} is being updated by another process; try again later", path.display());
    io::Error::new(ErrorKind::TimedOut, text)
}

trait Content: Write + Seek {
    fn truncate(&mut self, len: u64) -> io::Result<()>;
}

impl Content for File {
    fn truncate(&mut self, len: u64) -> io::Result<()> {
        self.set_len(len)
    }
}

/// 把內容從 `old` 換成 `new`。`new` 較短時先以換行補到舊長度、一次寫完再截短，
/// 沒有持鎖的讀取者看到的仍是合法 JSON。
fn replace_content(file: &mut impl Content, old: &[u8], new: &[u8]) -> io::Result<()> {
    let result = write_over(file, old.len(), new);
    if result.is_err() {
        // 回報原本的錯誤；寫回也失敗時沒有更多可做的。
        // 第二個參數只是補齊長度，截短以 old.len() 為準。
        let _ = write_over(file, new.len().max(old.len()), old);
    }
    result
}

fn write_over(file: &mut impl Content, length: usize, content: &[u8]) -> io::Result<()> {
    let mut padded = content.to_vec();
    padded.resize(content.len().max(length), b'\n');
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&padded)?;
    file.truncate(content.len() as u64)
}

#[cfg(test)]
mod tests;
