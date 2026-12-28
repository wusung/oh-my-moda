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

use super::capture::Limits;
use super::output::Finished;
use super::pipes::{self, Readers, Shared, SharedFile, Sink, Slot};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::process::{Child, Command};

/// SIGTERM 之後等待行程群組自行結束的寬限時間。
const GRACE: Duration = Duration::from_secs(2);
/// 寬限期間的輪詢間隔。
#[cfg(unix)]
const POLL: Duration = Duration::from_millis(50);

/// 逾時時，從各管線最多讀回這麼多 bytes 並附在錯誤訊息後（各自截斷）。
const TIMEOUT_ECHO_BYTES: usize = 16 * 1024;

/// 執行 `cmd` 並等待結束；超過 `limit` 即終止整個行程樹並回傳逾時錯誤（測試用）。
#[cfg(test)]
pub(crate) async fn output_with_timeout(cmd: Command, limit: Duration) -> anyhow::Result<Finished> {
    run_limited(cmd, limit, Limits::default()).await
}

/// 同上；輸出的門檻由呼叫端提供（測試用）。逾時即終止，不移入背景。
#[cfg(test)]
pub(super) async fn run_limited(cmd: Command, limit: Duration, limits: Limits) -> anyhow::Result<Finished> {
    match run_foreground(cmd, limit, limits, String::new(), u64::MAX).await? {
        Foreground::Done(output) => Ok(output),
        Foreground::Pending(pending) => Err(pending.stop_on_timeout(limit).await),
    }
}

/// 前景命令的結果。
pub(crate) enum Foreground {
    /// 命令在時限內結束。
    Done(Finished),
    /// 逾時且尚未終止：交給 [`Pending::detach`]（移入背景）或 [`Pending::stop_on_timeout`]（停止）。
    Pending(Pending),
}

/// 逾時、尚未終止的前景命令。行程、讀取 task 與行程樹守衛一併保留。
pub(crate) struct Pending {
    child: Child,
    guard: TreeGuard,
    shared: Arc<Shared>,
    slots: [Slot; 2],
    readers: Readers,
}

/// 在獨立行程群組執行 `cmd`（stdin 為 null）。`limit` 內結束回傳 [`Foreground::Done`]；
/// 逾時回傳 [`Foreground::Pending`]，不送訊號。`task_id` 與 `output_limit` 供移入背景時使用。
pub(crate) async fn run_foreground(
    mut cmd: Command,
    limit: Duration,
    limits: Limits,
    task_id: String,
    output_limit: u64,
) -> anyhow::Result<Foreground> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
    let mut child = cmd.spawn()?;
    let group = child.id();
    let guard = TreeGuard { pid: group };
    let shared = Shared::new(group.unwrap_or(0), task_id, limits, output_limit);
    let slots = [pipes::slot(Sink::default()), pipes::slot(Sink::default())];
    let mut readers = pipes::start_pumps(&mut child, Arc::clone(&slots[0]), Arc::clone(&slots[1]), &shared);
    let waited = tokio::time::timeout(limit, async {
        let status = child.wait().await;
        readers.join().await;
        status
    })
    .await;
    match waited {
        Ok(Ok(status)) => {
            if let Some(msg) = shared.failure() {
                guard.terminate(&mut child).await;
                return Err(anyhow::anyhow!(msg));
            }
            guard.disarm();
            Ok(Foreground::Done(Finished {
                status: status.code(),
                stdout: pipes::take_stream(&slots[0]),
                stderr: pipes::take_stream(&slots[1]),
                stored: limits.stored,
                group,
            }))
        }
        Ok(Err(e)) => {
            guard.terminate(&mut child).await;
            Err(e.into())
        }
        Err(_elapsed) => Ok(Foreground::Pending(Pending { child, guard, shared, slots, readers })),
    }
}

impl Pending {
    pub(crate) fn task_id(&self) -> &str {
        self.shared.task_id()
    }

    pub(crate) fn pgid(&self) -> u32 {
        self.shared.pgid()
    }

    /// 兩個串流改為寫入輸出檔（已擷取的內容先寫入，見 [`pipes::switch_both`]）。
    /// 失敗時兩個串流都留在記憶體，呼叫端改用 [`Pending::give_up`] 停止命令。
    pub(crate) fn attach_file(&self, file: &SharedFile) -> std::io::Result<()> {
        pipes::switch_both(&self.slots[0], &self.slots[1], file, &self.shared)
    }

    /// 交接成功：解除讀取 task 與行程樹守衛，回傳 `Child` 由監控 task 接手。
    pub(crate) fn detach(self) -> Child {
        let Pending { child, guard, readers, .. } = self;
        readers.release();
        guard.disarm();
        child
    }

    /// 移入失敗：終止命令；若是前景超過門檻則回傳該錯誤，否則回傳原逾時錯誤（裁決 6）。
    pub(crate) async fn give_up(self, limit: Duration) -> anyhow::Error {
        let failure = self.shared.failure();
        let timeout_err = self.stop_on_timeout(limit).await;
        match failure {
            Some(msg) => anyhow::anyhow!(msg),
            None => timeout_err,
        }
    }

    /// 不移入背景：終止整個行程樹，回傳逾時錯誤（文字與移入功能前相同）。
    pub(crate) async fn stop_on_timeout(self, limit: Duration) -> anyhow::Error {
        let out = Arc::clone(&self.slots[0]);
        let err = Arc::clone(&self.slots[1]);
        let Pending { mut child, guard, mut readers, .. } = self;
        guard.terminate(&mut child).await;
        // 行程群組已終止，管線會 EOF；寬限內等讀取 task 結束（逾時者由守衛 abort）。
        let _ = tokio::time::timeout(GRACE, readers.join()).await;
        anyhow::anyhow!(
            "Command timed out after {}s (limit set by OMMD_BASH_TIMEOUT_SECS)\n\n--- stdout (truncated) ---\n{}\n--- stderr (truncated) ---\n{}",
            limit.as_secs(),
            pipes::head_text(&out, TIMEOUT_ECHO_BYTES),
            pipes::head_text(&err, TIMEOUT_ECHO_BYTES),
        )
    }
}

/// 持有行程群組 ID（＝`sh` 的 pid）；未解除前被 drop 就終止整個行程樹。
pub(crate) struct TreeGuard {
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

/// 這個行程群組編號是否可送訊號：0 是自己的群組、1 是 killpg(1)＝kill(-1)（會送給所有行程），
/// 兩者都不送。純純量判斷，不實際發訊號（G7）。
pub(crate) fn can_signal_group(pgid: u32) -> bool {
    pgid > 1
}

#[cfg(unix)]
fn signal_group(pgid: u32, sig: libc::c_int) -> bool {
    // killpg(1) 等於 kill(-1)：會送給使用者的所有行程；0 是自己的群組。兩者都不送。
    if !can_signal_group(pgid) {
        return false;
    }
    // SAFETY: killpg 只送訊號，不涉及記憶體；pgid 來自本程序剛 spawn 的子程序。
    unsafe { libc::killpg(pgid as libc::pid_t, sig) == 0 }
}

/// 行程群組是否還有行程；只查詢。
#[cfg(unix)]
pub(super) fn is_running(pgid: u32) -> bool {
    signal_group(pgid, 0)
}

/// 以行程群組為單位停止：SIGTERM → 寬限 [`GRACE`] → SIGKILL。只查詢 killpg，不需持有 Child。
#[cfg(unix)]
pub(super) async fn stop_group(pgid: u32) {
    if pgid == 0 {
        return;
    }
    signal_group(pgid, libc::SIGTERM);
    let deadline = Instant::now() + GRACE;
    while Instant::now() < deadline {
        if !signal_group(pgid, 0) {
            return;
        }
        tokio::time::sleep(POLL).await;
    }
    if signal_group(pgid, 0) {
        signal_group(pgid, libc::SIGKILL);
    }
}

/// 對多個行程群組共用一次寬限停止：先全部送 SIGTERM，共用 [`GRACE`] 等待，
/// 還在的送 SIGKILL。避免逐群組等待導致離開時間過長。
#[cfg(unix)]
pub(super) async fn stop_groups(pgids: &[u32]) {
    let pids: Vec<u32> = pgids.iter().filter(|&&p| p != 0).copied().collect();
    if pids.is_empty() {
        return;
    }
    // 先全部送 SIGTERM
    for &pid in &pids {
        let _ = signal_group(pid, libc::SIGTERM);
    }
    // 共用一次 GRACE 等待
    let deadline = Instant::now() + GRACE;
    while Instant::now() < deadline {
        let all_done = pids.iter().all(|&pid| !signal_group(pid, 0));
        if all_done {
            return;
        }
        tokio::time::sleep(POLL).await;
    }
    // 還在的送 SIGKILL
    for &pid in &pids {
        if signal_group(pid, 0) {
            let _ = signal_group(pid, libc::SIGKILL);
        }
    }
}

/// Windows：對多個 PID 各送一次 taskkill。
#[cfg(windows)]
pub(super) async fn stop_groups(pgids: &[u32]) {
    let pids: Vec<u32> = pgids.iter().filter(|&&p| p != 0).copied().collect();
    if pids.is_empty() {
        return;
    }
    for &pid in &pids {
        let _ = taskkill(pid).status();
    }
}

/// Windows：對單一行程群組（PID）送 taskkill 做一次。
#[cfg(windows)]
pub(super) async fn stop_group(pgid: u32) {
    let _ = taskkill(pgid).status();
}

/// Windows 沒有行程群組，無從得知。
#[cfg(not(unix))]
pub(super) fn is_running(_pgid: u32) -> bool {
    false
}

#[cfg(unix)]
pub(super) async fn terminate_tree(pgid: u32, child: &mut Child) {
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
pub(super) async fn terminate_tree(pid: u32, child: &mut Child) {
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
    let mut c = oh_my_moda_config::env::subprocess::sensitive_command("taskkill");
    c.args(["/T", "/F", "/PID", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}
#[cfg(test)]
mod tests;
