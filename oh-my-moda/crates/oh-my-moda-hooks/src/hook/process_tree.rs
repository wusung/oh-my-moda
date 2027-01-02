//! hook 子程序樹的隔離與終止（D-112）。
//!
//! Unix：hook 在自己的 session 執行（同 Claude Code：沒有控制終端機），pgid＝`sh` 的 pid；
//! 逾時或 future 被丟棄（turn 中斷）時對整個群組送 SIGKILL，`sh` 啟動的子程序不殘留。
//! 其他平台只有 `kill_on_drop`（終止 `sh` 本身）。
use std::process::Output;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, Command};
use tokio::time::error::Elapsed;

#[cfg(unix)]
pub(super) mod live;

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
pub(super) async fn wait_output(mut child: Child, limit: Duration) -> Result<std::io::Result<Output>, Elapsed> {
    // 宣告順序：丟棄時 `guard` 先終止群組，登記後清除。
    #[cfg(unix)]
    let mut slot = live::Slot::claim(child.id());
    let guard = TreeGuard { pid: child.id() };
    let (stdout, stderr) = (child.stdout.take(), child.stderr.take());
    let waited = tokio::time::timeout(limit, async {
        let status = async {
            let status = child.wait().await;
            #[cfg(unix)]
            slot.release(); // 回收後立刻清除；背景程序仍持有管線時，pid 不再屬於本 hook
            status
        };
        let (status, stdout, stderr) = tokio::try_join!(status, read_all(stdout), read_all(stderr))?;
        Ok(Output { status, stdout, stderr })
    })
    .await;
    if let Ok(Ok(_)) = &waited {
        guard.disarm();
    }
    waited
}

async fn read_all(pipe: Option<impl AsyncRead + Unpin>) -> std::io::Result<Vec<u8>> {
    let mut out = Vec::new();
    if let Some(mut pipe) = pipe {
        pipe.read_to_end(&mut out).await?;
    }
    Ok(out)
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
