//! D-051：Bash 指令以獨立行程群組執行；逾時、I/O 錯誤或 future 被 drop 時
//! 終止整個行程樹（Claude Code 逾時會終止整個指令行程樹），孫程序
//! （例：`cargo test` 底下的測試程序）不再成為孤兒。
//!
//! - Unix：spawn 前 `process_group(0)`；逾時 `killpg(SIGTERM)` → 寬限
//!   [`GRACE`]（輪詢 `try_wait` 回收 `sh`、`killpg(pgid, 0)` 查群組是否仍在）
//!   → 仍在則 `killpg(SIGKILL)` → `wait` 回收。
//! - drop 路徑：[`TreeGuard`] 的 `Drop` 只送 `SIGKILL`，不 sleep、不阻塞 runtime。
//! - 輸出邊讀邊存，見 [`super::capture`]；總量超過上限視同 I/O 錯誤（SA-314）。
//! - Windows：`taskkill /T /F /PID <pid>` 終止整棵樹。

use super::capture::{read_all, Limits};
use super::output::Finished;
use std::io;
use std::process::Stdio;
use std::sync::atomic::AtomicU64;
use std::time::Duration;
use tokio::process::{Child, Command};

/// SIGTERM 之後等待行程群組自行結束的寬限時間。
const GRACE: Duration = Duration::from_secs(2);
/// 寬限期間的輪詢間隔。
#[cfg(unix)]
const POLL: Duration = Duration::from_millis(50);

/// 執行 `cmd`（擷取 stdout／stderr、stdin 為 null），超過 `limit` 即終止整個
/// 行程樹並回傳逾時錯誤（訊息與先前 `tokio::time::timeout` 相同）。
pub(crate) async fn output_with_timeout(cmd: Command, limit: Duration) -> anyhow::Result<Finished> {
    run_limited(cmd, limit, Limits::default()).await
}

/// 同上；輸出的門檻由呼叫端提供（測試用）。
pub(super) async fn run_limited(mut cmd: Command, limit: Duration, limits: Limits) -> anyhow::Result<Finished> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
    let mut child = cmd.spawn()?;
    let group = child.id();
    let guard = TreeGuard { pid: group };
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    let total = AtomicU64::new(0);
    let run = async {
        let (out, err, status) =
            tokio::try_join!(read_all(&mut stdout, &total, &limits), read_all(&mut stderr, &total, &limits), child.wait())?;
        Ok::<_, io::Error>(Finished { status: status.code(), stdout: out, stderr: err, stored: limits.stored, group })
    };
    let res = tokio::time::timeout(limit, run).await;
    // 逾時後不再等待讀取管線：脫離群組的程序可能仍持有管線。
    drop((stdout, stderr));
    match res {
        Ok(Ok(output)) => {
            guard.disarm();
            Ok(output)
        }
        Ok(Err(e)) => {
            guard.terminate(&mut child).await;
            Err(e.into())
        }
        Err(_elapsed) => {
            guard.terminate(&mut child).await;
            Err(anyhow::anyhow!(
                "Command timed out after {}s (limit set by OMMD_BASH_TIMEOUT_SECS)",
                limit.as_secs()
            ))
        }
    }
}

/// 持有行程群組 ID（＝`sh` 的 pid）；未解除前被 drop 就終止整個行程樹。
struct TreeGuard {
    pid: Option<u32>,
}

impl TreeGuard {
    /// 指令正常完成：不再終止（使用者刻意背景化且已脫離管線的程序保留）。
    fn disarm(mut self) {
        self.pid = None;
    }

    /// 逾時路徑：先溫和終止、寬限後強制終止並回收。中途被取消時 pid 仍在，
    /// `Drop` 會補送 SIGKILL。
    async fn terminate(mut self, child: &mut Child) {
        if let Some(pid) = self.pid {
            terminate_tree(pid, child).await;
        }
        self.pid = None;
    }
}

impl Drop for TreeGuard {
    fn drop(&mut self) {
        if let Some(pid) = self.pid.take() {
            kill_tree_now(pid);
        }
    }
}

#[cfg(unix)]
fn signal_group(pgid: u32, sig: libc::c_int) -> bool {
    // SAFETY: killpg 只送訊號，不涉及記憶體；pgid 來自本程序剛 spawn 的子程序。
    unsafe { libc::killpg(pgid as libc::pid_t, sig) == 0 }
}

/// 行程群組是否還有行程；只查詢。
#[cfg(unix)]
pub(super) fn is_running(pgid: u32) -> bool {
    signal_group(pgid, 0)
}

/// Windows 沒有行程群組，無從得知。
#[cfg(not(unix))]
pub(super) fn is_running(_pgid: u32) -> bool {
    false
}

#[cfg(unix)]
async fn terminate_tree(pgid: u32, child: &mut Child) {
    signal_group(pgid, libc::SIGTERM);
    let deadline = tokio::time::Instant::now() + GRACE;
    loop {
        // 回收 `sh`，否則殭屍仍算群組成員，killpg(pgid, 0) 永遠成功。
        let _ = child.try_wait();
        if !signal_group(pgid, 0) {
            break;
        }
        if tokio::time::Instant::now() >= deadline {
            signal_group(pgid, libc::SIGKILL);
            break;
        }
        tokio::time::sleep(POLL).await;
    }
    let _ = child.wait().await;
}

#[cfg(unix)]
fn kill_tree_now(pgid: u32) {
    signal_group(pgid, libc::SIGKILL);
}

#[cfg(windows)]
async fn terminate_tree(pid: u32, child: &mut Child) {
    let _ = taskkill(pid).status();
    let _ = tokio::time::timeout(GRACE, child.wait()).await;
    let _ = child.start_kill();
    let _ = child.wait().await;
}

#[cfg(windows)]
fn kill_tree_now(pid: u32) {
    let _ = taskkill(pid).spawn();
}

#[cfg(windows)]
fn taskkill(pid: u32) -> std::process::Command {
    let mut c = std::process::Command::new("taskkill");
    c.args(["/T", "/F", "/PID", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}
#[cfg(test)]
mod tests;
