//! 整合測試共用的 PTY 輔助模組（D-150）。以 `#[path = "common/pty.rs"] mod pty;` 引用。
//!
//! 主控端只要還有任何行程開著，從端就收不到掛斷通知，`ommd` 會一直等輸入。因此：
//! - 兩端在開啟當下就帶 `O_CLOEXEC`，並行測試的子行程不會繼承別人的 PTY；
//! - 子行程自成 session 並以 PTY 為控制終端，測試行程被 SIGKILL 時由核心送出 SIGHUP；
//! - [`PtyChild`] 丟棄時（含 panic）終止並回收子行程。
#![allow(dead_code)] // 每個測試檔只用到其中一部分

mod signals;

use std::fs::File;
use std::ops::{Deref, DerefMut};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};

/// 開一組 PTY，回傳 (主控端, 從端)。`size` 為 (欄, 列)；`None` 時終端大小未知。
pub fn open(size: Option<(u16, u16)>) -> (File, File) {
    // SAFETY: 標準 POSIX PTY 開啟流程；每個 fd 開啟後立即交由 File 擁有。
    unsafe {
        let fd = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(fd >= 0, "posix_openpt failed");
        let master = File::from_raw_fd(fd);
        assert_eq!(libc::grantpt(fd), 0, "grantpt failed");
        assert_eq!(libc::unlockpt(fd), 0, "unlockpt failed");
        let fd = libc::open(slave_name(&master).as_ptr(), libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC);
        assert!(fd >= 0, "open pty slave failed");
        let slave = File::from_raw_fd(fd);
        if let Some((ws_col, ws_row)) = size {
            let size = libc::winsize { ws_row, ws_col, ws_xpixel: 0, ws_ypixel: 0 };
            assert_eq!(libc::ioctl(fd, libc::TIOCSWINSZ, &size), 0, "TIOCSWINSZ failed");
        }
        (master, slave)
    }
}

/// 從端的裝置路徑。用 `ptsname_r`：`ptsname` 的共用緩衝區會被並行測試覆寫。
pub fn slave_name(master: &File) -> std::ffi::CString {
    let mut name = [0 as libc::c_char; 128];
    // SAFETY: 緩衝區長度正確；成功時內容以 NUL 結尾。
    unsafe {
        assert_eq!(libc::ptsname_r(master.as_raw_fd(), name.as_mut_ptr(), name.len()), 0, "ptsname_r failed");
        std::ffi::CStr::from_ptr(name.as_ptr()).to_owned()
    }
}

/// 主控端改為非阻塞：沒有輸出時 `read` 立即返回錯誤。
pub fn set_nonblocking(master: &File) {
    // SAFETY: fd 在 `master` 存活期間有效。
    unsafe {
        let flags = libc::fcntl(master.as_raw_fd(), libc::F_GETFL);
        assert_eq!(libc::fcntl(master.as_raw_fd(), libc::F_SETFL, flags | libc::O_NONBLOCK), 0, "O_NONBLOCK failed");
    }
}

/// 以 `slave` 為標準輸入、輸出、錯誤與控制終端啟動 `cmd`。
/// `cmd` 在返回時丟棄，測試行程不會多留從端。
pub fn spawn(mut cmd: Command, slave: &File) -> PtyChild {
    let io = || Stdio::from(slave.try_clone().expect("dup pty slave"));
    cmd.stdin(io()).stdout(io()).stderr(io());
    // SAFETY: setsid／ioctl 皆為 async-signal-safe；fd 0 已是從端。
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 || libc::ioctl(0, libc::TIOCSCTTY as _, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            signals::restore_defaults()
        });
    }
    PtyChild(cmd.spawn().expect("spawn on pty"))
}

/// PTY 上的子行程；丟棄時終止它的行程群組並回收。
pub struct PtyChild(Child);

impl Deref for PtyChild {
    type Target = Child;
    fn deref(&self) -> &Child {
        &self.0
    }
}

impl DerefMut for PtyChild {
    fn deref_mut(&mut self) -> &mut Child {
        &mut self.0
    }
}

impl Drop for PtyChild {
    fn drop(&mut self) {
        // 已回收的 pid 可能被重用，只在子行程仍未回收時送訊號。
        if let Ok(None) = self.0.try_wait() {
            // SAFETY: 子行程以 setsid 啟動，行程群組 id 等於它的 pid，且尚未回收。
            unsafe { libc::kill(-(self.0.id() as libc::pid_t), libc::SIGKILL) };
            let _ = self.0.wait();
        }
    }
}
