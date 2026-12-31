//! 命令執行前核對 `bwrap` 的掛載結果（FR-073-21、FR-073-23）。
//!
//! `bwrap` 掛載時會跟隨連結。檢查路徑之後、掛載之前，另一個命令若把目錄換成連結，連結的目標就會變成可寫。
//! 唯讀與遮蓋的掛載也會落到別處，使原處變成可寫或可讀。換掉路徑的可能是另一個會話，所以不論位置是否在
//! 本命令的可寫範圍內都要核對：`bwrap` 掛載完先停住（`--block-fd`），每個掛載都在原處且內容正確才放行命令。

use oh_my_moda_config::permission::resolve::is_absent;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, ErrorKind};
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

/// 等 `bwrap` 掛載完成的上限。
const WAIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_micros(200);

/// 核對遮蓋時，沙箱內外交替查看的次數：另一個命令若不斷互換兩個目錄，單次查看可能剛好都相符。
const ROUNDS: usize = 8;

/// 裝置與 inode 編號。
type Identity = (u64, u64);

/// 不經過任何連結找到的檔案或目錄。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Node {
    identity: Identity,
    pub is_dir: bool,
    is_file: bool,
    /// 所在的掛載是唯讀。
    read_only: bool,
    mount: u64,
}

/// 沙箱內應看到的內容。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum View {
    Writable,
    ReadOnly,
    /// 以空目錄或 `/dev/null` 遮住，原本的內容不得看到。
    Masked,
    /// 以 `/dev/null` 蓋住佔位檔：底下沒有要遮住的內容，只要原處不可寫。
    Placeholder,
}

/// 掛載後 `path` 應有的樣子。
#[derive(Debug, PartialEq)]
pub(super) struct Expected {
    pub path: PathBuf,
    pub view: View,
    /// 檢查時主機上的檔案或目錄。
    pub original: Node,
}

/// 從 `root` 開啟 `path`，不跟隨任何一層連結；途中有連結時回 `Interrupted`。
fn open_in(root: &str, path: &Path) -> io::Result<File> {
    let mut file = File::open(root)?;
    for name in path.components().filter(|c| *c != Component::RootDir) {
        let name = std::ffi::CString::new(name.as_os_str().as_bytes())?;
        // SAFETY: fd 與 C 字串在呼叫期間有效；成功時回傳新的 fd，由 File 接手。
        let next = unsafe {
            match libc::openat(file.as_raw_fd(), name.as_ptr(), libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC) {
                -1 => Err(io::Error::last_os_error()),
                fd => Ok(File::from_raw_fd(fd)),
            }
        };
        file = match next {
            // 開啟的是連結本身時，再往下一層會得到這個錯誤。
            Err(e) if e.kind() == ErrorKind::NotADirectory && file.metadata()?.is_symlink() => return Err(ErrorKind::Interrupted.into()),
            other => other?,
        };
    }
    if file.metadata()?.is_symlink() { Err(ErrorKind::Interrupted.into()) } else { Ok(file) }
}

/// 開啟主機上的 `path`（只供定位）。途中有連結或已不存在時回 `Interrupted`。
pub(super) fn open_real(path: &Path) -> io::Result<File> {
    open_in("/", path).map_err(|e| if is_absent(&e) { ErrorKind::Interrupted.into() } else { e })
}

// 不讀 `/proc/self/fdinfo`：ommd 設為 non-dumpable 後（D-187），Linux 5.13 之前的核心連自己的都不能讀。

/// `file` 所在掛載的編號，與 `mountinfo` 第 1 欄相同；Linux 5.8 之前的核心不提供（回 `None`，含 statx 本身不存在的 `ENOSYS`），改用 `mount_by_handle`。
fn mount_by_statx(file: &File) -> io::Result<Option<u64>> {
    // SAFETY: statx 全為整數，零值有效；fd 與空字串在呼叫期間有效。
    unsafe {
        let mut stat: libc::statx = std::mem::zeroed();
        if libc::statx(file.as_raw_fd(), c"".as_ptr(), libc::AT_EMPTY_PATH, libc::STATX_MNT_ID, &mut stat) != 0 {
            return match io::Error::last_os_error() {
                e if e.raw_os_error() == Some(libc::ENOSYS) => Ok(None),
                e => Err(e),
            };
        }
        Ok((stat.stx_mask & libc::STATX_MNT_ID != 0).then_some(stat.stx_mnt_id))
    }
}

/// 同上，供較舊的核心使用。不支援 file handle 的檔案系統會回錯誤。
fn mount_by_handle(file: &File) -> io::Result<u64> {
    let mut mount: libc::c_int = 0;
    // 長度 0：只要掛載編號，核心填入後以 EOVERFLOW 回報放不下 handle。
    let mut handle = libc::file_handle { handle_bytes: 0, handle_type: 0, f_handle: [] };
    // SAFETY: 指標在呼叫期間有效；長度為 0，核心不會寫入 handle 的內容。
    let done = unsafe { libc::name_to_handle_at(file.as_raw_fd(), c"".as_ptr(), &mut handle, &mut mount, libc::AT_EMPTY_PATH) };
    match io::Error::last_os_error() {
        e if done != 0 && e.raw_os_error() != Some(libc::EOVERFLOW) => Err(e),
        _ => u64::try_from(mount).map_err(|_| ErrorKind::InvalidData.into()),
    }
}

fn node(root: &str, path: &Path) -> io::Result<Node> {
    let file = open_in(root, path)?;
    let meta = file.metadata()?;
    // SAFETY: statvfs 全為整數，零值有效；fd 在呼叫期間有效。
    let read_only = unsafe {
        let mut stat: libc::statvfs = std::mem::zeroed();
        if libc::fstatvfs(file.as_raw_fd(), &mut stat) != 0 {
            return Err(io::Error::last_os_error());
        }
        stat.f_flag & libc::ST_RDONLY != 0
    };
    let mount = match mount_by_statx(&file)? {
        Some(id) => id,
        None => mount_by_handle(&file)?,
    };
    Ok(Node { identity: (meta.dev(), meta.ino()), is_dir: meta.is_dir(), is_file: meta.is_file(), read_only, mount })
}

/// 主機上的 `path`；確定不存在時回 `None`，本身或途中是連結時回 `Interrupted`。
pub(super) fn lookup(path: &Path) -> io::Result<Option<Node>> {
    match node("/", path) {
        Err(e) if is_absent(&e) => Ok(None),
        other => other.map(Some),
    }
}

/// 等行程 `pid` 的掛載完成並核對。`Err` 為不得執行命令的原因；行程已結束時回 `Ok`，由 `bwrap` 自己回報錯誤。
pub(super) fn verify(pid: i64, pidfd: &OwnedFd, checks: &[Expected]) -> Result<(), String> {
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
    let root = format!("/proc/{pid}/root");
    // 先開啟再讀掛載表：內容與掛載編號由同一次開啟取得，中途互換目錄也不會湊成相符。
    let nodes: Vec<io::Result<Node>> = checks.iter().map(|check| node(&root, &check.path)).collect();
    let mounts = std::fs::read(format!("/proc/{pid}/mountinfo")).map_err(|e| format!("無法核對沙箱的掛載：{e}"))?;
    let points = mount_points(&mounts);
    for (check, inside) in checks.iter().zip(nodes) {
        let mounted = |n: &Node| points.get(&n.mount).is_some_and(|point| point == check.path.as_os_str().as_bytes());
        if !inside.is_ok_and(|inside| mounted(&inside) && check.matches(&root, &inside)) {
            return Err(format!("{} 在建立沙箱時被換掉", check.path.display()));
        }
    }
    Ok(())
}

impl Expected {
    /// 沙箱內看到的 `inside` 符合預期。
    fn matches(&self, root: &str, inside: &Node) -> bool {
        let on_host = || lookup(&self.path).ok().flatten().map(|now| now.identity);
        // 主機上本來就唯讀的位置，掛載後仍是唯讀。
        let read_only = self.view != View::Writable || self.original.read_only;
        if inside.read_only != read_only {
            return false;
        }
        if self.view == View::Placeholder {
            return inside.identity != self.original.identity;
        }
        if self.view == View::Masked {
            // 遮蓋的內容看不出蓋在哪個目錄上，所以主機上的該處也必須仍是原來的內容。
            return inside.identity != self.original.identity
                && (0..ROUNDS).all(|_| on_host() == Some(self.original.identity) && node(root, &self.path).is_ok_and(|n| n.mount == inside.mount));
        }
        // 編輯器與 ommd 以改名取代檔案來存檔：掛載的若就是該處現在的檔案，同樣正確。
        inside.identity == self.original.identity || (inside.is_file && on_host() == Some(inside.identity))
    }
}

/// `mountinfo` 中各掛載的編號與掛載點。
fn mount_points(mountinfo: &[u8]) -> HashMap<u64, Vec<u8>> {
    let lines = mountinfo.split(|b| *b == b'\n');
    let parse = |line: &[u8]| {
        let mut fields = line.split(|b| *b == b' ');
        let id = std::str::from_utf8(fields.next()?).ok()?.parse().ok()?;
        Some((id, unescape(fields.nth(3)?)))
    };
    lines.filter_map(parse).collect()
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

/// 最多等 `timeout_ms` 毫秒，行程是否已結束。`poll` 被訊號中斷（EINTR）時
/// 剩餘時間繼續等待，不視為行程尚未結束。
pub(super) fn has_exited(pidfd: i32, timeout_ms: libc::c_int) -> bool {
    let mut poll = libc::pollfd { fd: pidfd, events: libc::POLLIN, revents: 0 };
    let start = std::time::Instant::now();
    let deadline = start + std::time::Duration::from_millis(timeout_ms as u64);
    loop {
        let remaining = deadline
            .saturating_duration_since(start.elapsed())
            .as_millis()
            .clamp(0, i64::MAX as u128) as i64
            .max(0) as libc::c_int;
        // SAFETY: 只傳入一個有效的 pollfd。
        match unsafe { libc::poll(&mut poll, 1, remaining) } {
            n if n == 1 => return true,
            -1 => match io::Error::last_os_error().raw_os_error() {
                Some(libc::EINTR) => continue,
                _ => return false,
            },
            _ => return false,
        }
    }
}

pub(super) fn kill(pidfd: BorrowedFd) {
    // SAFETY: 只送訊號；pidfd 指向的行程不會因編號重複使用而改變。
    unsafe { libc::syscall(libc::SYS_pidfd_send_signal, pidfd.as_raw_fd(), libc::SIGKILL, std::ptr::null::<libc::siginfo_t>(), 0) };
}

#[cfg(test)]
mod tests;
