//! 在同一個 inode 覆寫既有檔案（D-375）。
//!
//! 沙箱逐檔掛載來保護或隱藏檔案；主機端以 `rename` 取代該檔時，執行中沙箱內的掛載會被卸除，
//! 受保護的檔案變成可寫、被隱藏的變成可讀。所以落在這兩類的檔案一律原地寫入。

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// 覆寫既有的 `path` 並回 `true`；不存在時什麼都不做，回 `false`，由呼叫端建立。
/// `path` 是符號連結時寫到目標，連結保留。`permissions` 為 `None` 時權限不變。
/// 寫入失敗時寫回舊內容並回報錯誤；不留備份檔（憑證的備份不在沙箱的隱藏清單內）。
pub fn overwrite(path: &Path, new: &[u8], permissions: Option<Permissions>) -> io::Result<bool> {
    let real = match fs::canonicalize(path) {
        Ok(real) => real,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    let mut file = open(&real)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(ErrorKind::InvalidInput, format!("{} is not a regular file", real.display())));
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
        let _ = write_over(file, new.len().max(old.len()), old);
    }
    result
}

fn write_over(file: &mut impl Content, length: usize, new: &[u8]) -> io::Result<()> {
    let mut padded = new.to_vec();
    padded.resize(new.len().max(length), b'\n');
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&padded)?;
    file.truncate(new.len() as u64)
}

#[cfg(test)]
mod tests;
