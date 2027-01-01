//! 逐層開啟路徑，任何一層是符號連結都不跟隨（沙箱掛載檢查與檔案快照還原共用）。

use std::ffi::CString;
use std::fs::File;
use std::io::{self, ErrorKind};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path};

/// Linux 只取得定位用的 fd；其他系統沒有 `O_PATH`。
#[cfg(target_os = "linux")]
const WALK: libc::c_int = libc::O_PATH;
#[cfg(not(target_os = "linux"))]
const WALK: libc::c_int = libc::O_RDONLY | libc::O_NONBLOCK;

/// 從 `root` 開啟 `path`，不跟隨任何一層連結；途中有連結時回 `Interrupted`。
pub(crate) fn open_in(root: &str, path: &Path) -> io::Result<File> {
    let mut file = File::open(root)?;
    for name in path.components().filter(|c| *c != Component::RootDir) {
        let name = CString::new(name.as_os_str().as_bytes())?;
        // SAFETY: fd 與 C 字串在呼叫期間有效；成功時回傳新的 fd，由 File 接手。
        let next = unsafe {
            match libc::openat(file.as_raw_fd(), name.as_ptr(), WALK | libc::O_NOFOLLOW | libc::O_CLOEXEC) {
                -1 => Err(io::Error::last_os_error()),
                fd => Ok(File::from_raw_fd(fd)),
            }
        };
        file = match next {
            // 開啟的是連結本身時，再往下一層會得到這個錯誤。
            Err(e) if e.kind() == ErrorKind::NotADirectory && file.metadata()?.is_symlink() => return Err(ErrorKind::Interrupted.into()),
            Err(e) if e.raw_os_error() == Some(libc::ELOOP) => return Err(ErrorKind::Interrupted.into()),
            other => other?,
        };
    }
    if file.metadata()?.is_symlink() { Err(ErrorKind::Interrupted.into()) } else { Ok(file) }
}
