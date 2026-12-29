//! 沙箱內的啟動程式（SA-336 裁決 1、2、5）。
//!
//! 沙箱內由 `/proc/self/fd/<E>`（ommd 自己的執行檔）以本模組的標記參數啟動，依序：
//! 1. 關閉 E（已載入，之後不需要）。
//! 2. 在 `127.0.0.1:0` 建立 listener，以 `SCM_RIGHTS` 經 socketpair（C）傳回 ommd。
//! 3. 關閉 listener 與 C，設定 proxy 環境變數，`exec` 使用者命令（bash）。
//!
//! 任何一步失敗都以非 0 結束，不執行使用者命令。不載入設定、不啟動 tokio。
//! 父行程端的 [`receive`] 在啟動程式結束（pidfd）或逾時時回錯誤。

use std::convert::Infallible;
use std::ffi::{OsStr, OsString};
use std::io;
use std::net::TcpListener;
use std::os::fd::{AsRawFd, BorrowedFd, FromRawFd, OwnedFd, RawFd};
use oh_my_moda_config::env::subprocess::sensitive_command;
use std::os::unix::process::CommandExt;
use std::time::Duration;

/// 啟動程式的標記參數（`argv[1]`）。
pub const MARKER: &str = "--ommd-sandbox-net-launch";

/// 沙箱內 bash 收到的 `NO_PROXY`：沙箱有自己的 localhost，直接連線。
const NO_PROXY: &str = "localhost,127.0.0.1,::1";

/// 等待 listener 的上限（裁決：10 秒；啟動程式結束時由 pidfd 立即回錯誤）。
pub const RECEIVE_TIMEOUT: Duration = Duration::from_secs(10);

/// `main` 最前面呼叫：`argv[1]` 是標記時不返回（以啟動程式的結果結束行程）。其他情況直接返回。
pub fn enter() {
    let args: Vec<OsString> = std::env::args_os().collect();
    if args.get(1).map(OsString::as_os_str) != Some(OsStr::new(MARKER)) {
        return;
    }
    match run(&args[2..]) {
        Ok(never) => match never {},
        Err(error) => {
            eprintln!("ommd: sandbox network: {error}");
            std::process::exit(1);
        }
    }
}

/// 只在 `exec` 失敗或前置步驟失敗時返回錯誤。`args`：`<C> <E> -- <程式> <引數…>`。
fn run(args: &[OsString]) -> Result<Infallible, String> {
    let fd = |i: usize| -> Result<RawFd, String> {
        args.get(i).and_then(|a| a.to_str()).and_then(|a| a.parse().ok()).ok_or_else(|| "啟動參數錯誤".to_string())
    };
    let c = fd(0)?;
    fd(1)?; // E 的編號只檢查格式；E 與其他多餘的 fd 由 close_fds_except 一併關閉
    if args.get(2).map(OsString::as_os_str) != Some(OsStr::new("--")) {
        return Err("啟動參數錯誤".to_string());
    }
    let program = args.get(3).ok_or("缺少要執行的命令")?;
    // 關閉除 C 以外的所有 fd（含 E 與 bwrap 繼承下來的 pipe）：沙箱內的命令不得看到它們（AC-073-12）。
    close_fds_except(c)?;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|err| format!("無法建立本機 listener：{err}"))?;
    let port = listener.local_addr().map_err(|err| format!("無法讀取 listener 位址：{err}"))?.port();
    send_listener(c, listener.as_raw_fd()).map_err(|err| format!("無法把 listener 傳回 ommd：{err}"))?;
    drop(listener);
    // SAFETY: C 的所有權在這裡結束，之後不再使用。
    unsafe { libc::close(c) };

    let proxy = format!("http://127.0.0.1:{port}");
    // 啟動程式的環境已由 ommd 在啟動 bwrap 前移除金鑰，留下的是設定明確給命令的值；
    // sensitive_command 會再移除一次，所以要補回目前環境，行為才與沒有隔離網路時相同。
    let mut cmd = sensitive_command(program);
    cmd.envs(std::env::vars_os());
    cmd.args(&args[4..]);
    for key in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "http_proxy", "https_proxy", "all_proxy"] {
        cmd.env(key, &proxy);
    }
    cmd.env("NO_PROXY", NO_PROXY).env("no_proxy", NO_PROXY);
    Err(format!("無法執行命令：{}", cmd.exec()))
}

/// 關閉 `keep` 以外的所有 fd（3 以上）。優先用 `close_range`（兩段：`3..keep`、`keep+1..=u32::MAX`）；
/// 核心回 `ENOSYS` 時改為列出 `/proc/self/fd` 逐一關閉。任何一種失敗都回錯誤，呼叫端不得執行命令。
fn close_fds_except(keep: RawFd) -> Result<(), String> {
    if keep < 3 {
        return Err("啟動參數錯誤：C 的編號小於 3".to_string());
    }
    let keep = keep as u32;
    for (first, last) in [(3, keep - 1), (keep + 1, u32::MAX)] {
        if first > last {
            continue;
        }
        // SAFETY: close_range 只關閉指定範圍的 fd，不讀寫記憶體。
        if unsafe { libc::syscall(libc::SYS_close_range, first as libc::c_uint, last as libc::c_uint, 0 as libc::c_uint) } == 0 {
            continue;
        }
        let err = io::Error::last_os_error();
        if err.raw_os_error() != Some(libc::ENOSYS) {
            return Err(format!("無法關閉多餘的 fd，命令未執行：{err}"));
        }
        return close_listed_fds(keep as RawFd);
    }
    Ok(())
}

/// `close_range` 不可用時的後備：先收集 `/proc/self/fd` 的編號（關閉目錄本身之前），再逐一關閉。
fn close_listed_fds(keep: RawFd) -> Result<(), String> {
    let numbers: Vec<RawFd> = std::fs::read_dir("/proc/self/fd")
        .map_err(|e| format!("無法列出 /proc/self/fd，命令未執行：{e}"))?
        .flatten()
        .filter_map(|entry| entry.file_name().to_str().and_then(|s| s.parse().ok()))
        .collect();
    for fd in numbers {
        if fd >= 3 && fd != keep {
            // SAFETY: 每個編號只關閉一次；列舉時已是開著的 fd，EBADF 表示已關閉，忽略。
            if unsafe { libc::close(fd) } == -1 {
                let err = io::Error::last_os_error();
                if err.raw_os_error() != Some(libc::EBADF) {
                    return Err(format!("無法關閉 fd {fd}，命令未執行：{err}"));
                }
            }
        }
    }
    Ok(())
}

/// 以 `SCM_RIGHTS` 送出一個 fd，附帶一個位元組的資料。
fn send_listener(sock: RawFd, fd: RawFd) -> io::Result<()> {
    let byte = [0u8];
    let mut iov = libc::iovec { iov_base: byte.as_ptr().cast_mut().cast(), iov_len: 1 };
    // SAFETY: CMSG_SPACE 只計算大小。
    let space = unsafe { libc::CMSG_SPACE(size_of::<RawFd>() as _) } as usize;
    // 對齊的緩衝區：cmsghdr 需要 8 位元組對齊。
    let mut control = [0u64; 8];
    // SAFETY: msghdr 全為整數與指標，零值合法；指標都指向仍然存活的本地變數。
    let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
    msg.msg_iov = &mut iov;
    msg.msg_iovlen = 1;
    msg.msg_control = control.as_mut_ptr().cast();
    msg.msg_controllen = space as _;
    // SAFETY: control 足夠容納一個 cmsghdr 與一個 fd；CMSG_* 只在它的範圍內寫入。
    unsafe {
        let header = libc::CMSG_FIRSTHDR(&msg);
        (*header).cmsg_level = libc::SOL_SOCKET;
        (*header).cmsg_type = libc::SCM_RIGHTS;
        (*header).cmsg_len = libc::CMSG_LEN(size_of::<RawFd>() as _) as _;
        std::ptr::write_unaligned(libc::CMSG_DATA(header).cast::<RawFd>(), fd);
        // 被訊號中斷時重送；sendmsg 失敗（例如對端已關閉）才回錯誤。
        while libc::sendmsg(sock, &msg, 0) < 0 {
            let err = io::Error::last_os_error();
            if err.kind() != io::ErrorKind::Interrupted {
                return Err(err);
            }
        }
    }
    Ok(())
}

/// 父行程端：等待啟動程式經 `sock` 傳回 listener。`pidfd` 先結束（啟動程式失敗）時立即回錯誤。
pub fn receive(sock: &OwnedFd, pidfd: BorrowedFd, timeout: Duration) -> io::Result<OwnedFd> {
    let mut fds = [
        libc::pollfd { fd: sock.as_raw_fd(), events: libc::POLLIN, revents: 0 },
        libc::pollfd { fd: pidfd.as_raw_fd(), events: libc::POLLIN, revents: 0 },
    ];
    let deadline = std::time::Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        let ms = libc::c_int::try_from(remaining.as_millis()).unwrap_or(libc::c_int::MAX);
        // SAFETY: 傳入的兩個 pollfd 在呼叫期間有效。
        match unsafe { libc::poll(fds.as_mut_ptr(), 2, ms) } {
            -1 if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => {
                // 訊號中斷（例如視窗大小改變）：以剩餘時間重試，不把它當成失敗（SA-336 審查 4）。
                for fd in fds.iter_mut() {
                    fd.revents = 0;
                }
                continue;
            }
            -1 => return Err(io::Error::last_os_error()),
            0 if remaining.is_zero() => return Err(io::Error::new(io::ErrorKind::TimedOut, "等待啟動程式逾時")),
            0 => continue,
            _ => break,
        }
    }
    if fds[0].revents & libc::POLLIN != 0 {
        return recv_listener(sock.as_raw_fd());
    }
    if fds[1].revents != 0 {
        return Err(io::Error::other("啟動程式在傳回 listener 前已結束"));
    }
    Err(io::Error::other("等待啟動程式的訊號異常"))
}

fn recv_listener(sock: RawFd) -> io::Result<OwnedFd> {
    let mut byte = [0u8];
    let mut iov = libc::iovec { iov_base: byte.as_mut_ptr().cast(), iov_len: 1 };
    let mut control = [0u64; 8];
    // SAFETY: 同 send_listener。
    let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
    msg.msg_iov = &mut iov;
    msg.msg_iovlen = 1;
    msg.msg_control = control.as_mut_ptr().cast();
    msg.msg_controllen = std::mem::size_of_val(&control) as _;
    // SAFETY: 所有指標都指向仍然存活的本地緩衝區。MSG_CMSG_CLOEXEC 讓收到的 fd 不被後續 exec 繼承。
    let n = loop {
        let n = unsafe { libc::recvmsg(sock, &mut msg, libc::MSG_CMSG_CLOEXEC) };
        if n < 0 && io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
            continue;
        }
        break n;
    };
    if n < 0 {
        return Err(io::Error::last_os_error());
    }
    if n == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "啟動程式未傳回 listener"));
    }
    // SAFETY: 走訪 recvmsg 填入的控制訊息；只讀取 SCM_RIGHTS 的第一個 fd。
    unsafe {
        let mut header = libc::CMSG_FIRSTHDR(&msg);
        while !header.is_null() {
            if (*header).cmsg_level == libc::SOL_SOCKET && (*header).cmsg_type == libc::SCM_RIGHTS {
                let fd = std::ptr::read_unaligned(libc::CMSG_DATA(header).cast::<RawFd>());
                return Ok(OwnedFd::from_raw_fd(fd));
            }
            header = libc::CMSG_NXTHDR(&msg, header);
        }
    }
    Err(io::Error::other("啟動程式傳回的訊息沒有 fd"))
}

#[cfg(test)]
mod tests;
