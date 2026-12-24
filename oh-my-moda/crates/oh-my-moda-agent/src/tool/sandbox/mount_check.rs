//! 命令執行前核對 `bwrap` 的掛載結果（FR-073-21、FR-073-23）。
//!
//! `bwrap` 掛載時會跟隨連結。檢查路徑之後、掛載之前，另一個命令若把目錄換成連結，連結的目標就會變成可寫。
//! 因此讓 `bwrap` 掛載完先停住（`--block-fd`），核對每個目錄掛在原處、也仍是原來的目錄，才放行命令。

use std::io::{self, ErrorKind};
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

/// 等 `bwrap` 掛載完成的上限。
const WAIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_micros(200);

/// 裝置與 inode 編號。
type Identity = (u64, u64);

/// 掛載後 `path` 應是的檔案或目錄。
#[derive(Debug, PartialEq)]
pub(super) struct Expected {
    pub path: PathBuf,
    pub identity: Identity,
}

/// `path` 現在是哪個檔案或目錄，不跟隨任何一層連結。途中有連結或已不存在時回 `Interrupted`。
pub(super) fn identity(path: &Path) -> io::Result<Identity> {
    let mut dir = std::fs::File::open("/")?;
    for name in path.components().filter(|c| *c != Component::RootDir) {
        let name = std::ffi::CString::new(name.as_os_str().as_bytes())?;
        // SAFETY: fd 與 C 字串在呼叫期間有效；成功時回傳新的 fd，由 File 接手。
        dir = unsafe {
            match libc::openat(dir.as_raw_fd(), name.as_ptr(), libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC) {
                -1 => return Err(changed(io::Error::last_os_error())),
                fd => std::fs::File::from_raw_fd(fd),
            }
        };
        if dir.metadata()?.is_symlink() {
            return Err(ErrorKind::Interrupted.into());
        }
    }
    let meta = dir.metadata()?;
    Ok((meta.dev(), meta.ino()))
}

fn changed(e: io::Error) -> io::Error {
    if oh_my_moda_config::permission::resolve::is_absent(&e) { ErrorKind::Interrupted.into() } else { e }
}

/// 等行程 `pid` 的掛載完成並核對。`Err` 為不得執行命令的原因；行程已結束時回 `Ok`，由 `bwrap` 自己回報錯誤。
pub(super) fn verify(pid: i64, pidfd: &OwnedFd, checks: &[Expected]) -> Result<(), String> {
    if checks.is_empty() {
        return Ok(());
    }
    let deadline = Instant::now() + WAIT;
    while !is_mounted(pid) {
        if has_exited(pidfd.as_raw_fd(), 0) {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("無法核對沙箱的掛載".to_string());
        }
        std::thread::sleep(POLL);
    }
    let mounts = std::fs::read(format!("/proc/{pid}/mountinfo")).map_err(|e| format!("無法核對沙箱的掛載：{e}"))?;
    let points: Vec<Vec<u8>> = mounts.split(|b| *b == b'\n').filter_map(|line| line.split(|b| *b == b' ').nth(4)).map(unescape).collect();
    for Expected { path, identity } in checks {
        let inside = PathBuf::from(format!("/proc/{pid}/root")).join(path.strip_prefix("/").unwrap_or(path));
        let same = inside.symlink_metadata().is_ok_and(|meta| (meta.dev(), meta.ino()) == *identity);
        if !same || !points.iter().any(|point| point == path.as_os_str().as_bytes()) {
            return Err(format!("{} 在建立沙箱時被換掉", path.display()));
        }
    }
    Ok(())
}

/// `bwrap` 完成所有掛載後才切換到新的根目錄；其中的 `/dev` 是它新建的檔案系統，裝置編號與主機的不同。
fn is_mounted(pid: i64) -> bool {
    let device = |path: &str| std::fs::metadata(path).map(|meta| meta.dev());
    matches!((device(&format!("/proc/{pid}/root/dev")), device("/dev")), (Ok(inside), Ok(host)) if inside != host)
}

/// `mountinfo` 把空白、換行與反斜線寫成 `\` 加三位八進位數字。
fn unescape(field: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(field.len());
    let mut rest = field;
    while let Some((&byte, tail)) = rest.split_first() {
        let code = tail.get(..3).filter(|_| byte == b'\\').and_then(|d| u8::from_str_radix(std::str::from_utf8(d).ok()?, 8).ok());
        out.push(code.unwrap_or(byte));
        rest = if code.is_some() { &tail[3..] } else { tail };
    }
    out
}

/// 取得行程的 pidfd；行程已不存在時回 `None`。
pub(super) fn open_pidfd(pid: i64) -> io::Result<Option<OwnedFd>> {
    // SAFETY: pidfd_open 只讀取 pid；成功時回傳新的 fd，由 OwnedFd 接手。
    match unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) } {
        -1 => match io::Error::last_os_error() {
            e if e.raw_os_error() == Some(libc::ESRCH) => Ok(None),
            e => Err(e),
        },
        fd => Ok(Some(unsafe { OwnedFd::from_raw_fd(fd as i32) })),
    }
}

/// 最多等 `timeout_ms` 毫秒，行程是否已結束。
pub(super) fn has_exited(pidfd: i32, timeout_ms: libc::c_int) -> bool {
    let mut poll = libc::pollfd { fd: pidfd, events: libc::POLLIN, revents: 0 };
    // SAFETY: 只傳入一個有效的 pollfd。
    unsafe { libc::poll(&mut poll, 1, timeout_ms) == 1 }
}

pub(super) fn kill(pidfd: BorrowedFd) {
    // SAFETY: 只送訊號；pidfd 指向的行程不會因編號重複使用而改變。
    unsafe { libc::syscall(libc::SYS_pidfd_send_signal, pidfd.as_raw_fd(), libc::SIGKILL, std::ptr::null::<libc::siginfo_t>(), 0) };
}

#[cfg(test)]
mod tests;
