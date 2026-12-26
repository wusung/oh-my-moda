//! 不讓同一使用者的其他行程由 `/proc` 讀取本行程的環境變數與記憶體（D-187）。
//!
//! ommd 啟動子程序時會移除金鑰變數，但子程序仍可讀 `/proc/<ommd 的 PID>/environ`。
//! 設為 non-dumpable 後，核心拒絕讀取 `environ`、`mem`、`exe`、`cwd`、`root`、`fd`，也拒絕附加除錯器與產生 core dump；
//! `stat`、`cmdline`、`mountinfo` 不受影響。
//!
//! `exec` 會還原這個設定，所以每個 ommd 行程都在 `main` 開頭自己設定，由它啟動的程式不受影響。
//! 這不是安全邊界：root、`CAP_SYS_PTRACE`，以及 `exec` 到 `main` 之間的短暫時間都擋不住。

/// 失敗時印一行警告後繼續。
#[cfg(target_os = "linux")]
pub fn protect() {
    let off: libc::c_ulong = 0;
    // SAFETY: 只設定本行程的旗標，不涉及記憶體。
    if unsafe { libc::prctl(libc::PR_SET_DUMPABLE, off, off, off, off) } != 0 {
        let error = std::io::Error::last_os_error();
        // 不用 `eprintln!`：stderr 已關閉時會 panic。
        let _ = std::io::Write::write_fmt(
            &mut std::io::stderr(),
            format_args!("Warning: could not hide this process's environment from other processes via /proc: {error}\n"),
        );
    }
}

/// macOS 與 Windows 沒有 `/proc`。
#[cfg(not(target_os = "linux"))]
pub fn protect() {}

/// 在 `main` 判斷是否以 `rm` 執行（D-256）之後立即呼叫：只隱藏行程（D-187）。
/// 工作目錄登記另由 `register_cwd` 在 `--version`／`--help` 結束之後呼叫。
pub fn start() {
    protect();
}

/// 登記工作目錄供清理腳本判斷使用中（D-187）。`--version`、`--help` 不需要登記，必須在它們結束之後才呼叫。
pub fn register_cwd() {
    #[cfg(target_os = "linux")]
    crate::active_registry::enroll();
}
