//! hook 子程序樹的隔離與終止（D-112）。
//!
//! Unix：hook 在自己的 session 執行（同 Claude Code：沒有控制終端機），pgid＝`sh` 的 pid；
//! 逾時或 future 被丟棄（turn 中斷）時對整個群組送 SIGKILL，`sh` 啟動的子程序不殘留。
//! 其他平台只有 `kill_on_drop`（終止 `sh` 本身）。
use std::process::Output;
use std::time::Duration;
use tokio::process::{Child, Command};
use tokio::time::error::Elapsed;

/// spawn 前設定：讓 hook 成為新 session／行程群組的領導者。
pub(super) fn isolate(cmd: &mut Command) {
    cmd.kill_on_drop(true);
    #[cfg(unix)]
    // SAFETY: 閉包在 fork 後、exec 前執行，只呼叫 async-signal-safe 的 setsid。
    unsafe {
        cmd.pre_exec(|| match libc::setsid() {
            -1 => Err(std::io::Error::last_os_error()),
            _ => Ok(()),
        });
    }
}

/// 等待 hook 結束並收集輸出；逾時、等待失敗或 future 被丟棄時終止整個子程序樹。
pub(super) async fn wait_output(child: Child, limit: Duration) -> Result<std::io::Result<Output>, Elapsed> {
    let guard = TreeGuard { pid: child.id() };
    let waited = tokio::time::timeout(limit, child.wait_with_output()).await;
    if let Ok(Ok(_)) = &waited {
        guard.disarm();
    }
    waited
}

/// 未 [`disarm`](Self::disarm) 就被丟棄時終止整個群組。
struct TreeGuard {
    pid: Option<u32>,
}

impl TreeGuard {
    /// hook 已自行結束：保留它刻意留在背景的程序。
    fn disarm(mut self) {
        self.pid = None;
    }
}

impl Drop for TreeGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Some(pid) = self.pid.take() {
            // SAFETY: killpg 只送訊號；pgid 來自本程序剛 spawn 的子程序。
            unsafe { libc::killpg(pid as libc::pid_t, libc::SIGKILL) };
        }
    }
}
