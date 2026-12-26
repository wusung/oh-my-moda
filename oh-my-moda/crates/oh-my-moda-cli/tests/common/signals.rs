//! 子行程的訊號處置（D-286）。
//!
//! `SIG_IGN` 會跨 `exec` 繼承：在背景執行的 `cargo test`（非互動 shell 的 `&`、`nohup`）忽略 SIGINT、SIGQUIT 或 SIGHUP，
//! 受測的 `ommd` 也跟著忽略，Ctrl+C 與終止訊號的測試就會逾時。啟動受測行程前一律還原成預設。
#![allow(dead_code)] // 部分平台不使用

/// 供 `pre_exec` 呼叫；`signal` 為 async-signal-safe。
pub fn restore_defaults() -> std::io::Result<()> {
    for signal in [libc::SIGHUP, libc::SIGINT, libc::SIGQUIT, libc::SIGTERM] {
        // SAFETY: 只在 fork 後的子行程內設定處置，沒有使用處理函式。
        if unsafe { libc::signal(signal, libc::SIG_DFL) } == libc::SIG_ERR {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}
