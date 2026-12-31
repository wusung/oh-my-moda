//! statusLine 命令的單次執行（REQ-076 FR-076-02/06/07、NFR-076-01/02）。
//!
//! 以 `sh -c <command>` 執行，會話狀態 JSON 經 stdin 傳入；`COLUMNS`／`LINES`
//! 每次執行注入。逾時（預設 5 秒）或被新事件取消時，整個 process group
//! 一併終止；stdout 超過上限的部分丟棄；stderr 不顯示，只寫 debug log。

use oh_my_moda_config::env::subprocess::sensitive_command;
use std::io::{Read, Write};
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

/// 單次執行的上限。
#[derive(Debug, Clone, Copy)]
pub struct ExecLimits {
    /// 逾時：超過即終止腳本並保留上一次輸出（FR-076-06、NFR-076-02）。
    pub timeout: Duration,
    /// stdout 擷取上限（bytes）；超出部分丟棄（NFR-076-02）。
    pub max_bytes: usize,
}

impl Default for ExecLimits {
    fn default() -> Self {
        Self { timeout: Duration::from_secs(5), max_bytes: 64 * 1024 }
    }
}

/// 單次執行結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecOutcome {
    /// 正常結束（exit 0），附 stdout（未消毒）。
    Output(String),
    /// 無法啟動或非 0 結束；保留上一次輸出。
    Failed(String),
    /// 逾時被終止；保留上一次輸出。
    TimedOut,
    /// 執行中收到新事件而被終止（FR-076-04）。
    Cancelled,
}

/// 執行一次 statusLine 命令。`cancel` 於等待期間反覆呼叫，回傳 `true` 即終止。
pub fn run_command(
    command: &str,
    stdin_json: &str,
    size: (u16, u16),
    limits: ExecLimits,
    cancel: &mut dyn FnMut() -> bool,
) -> ExecOutcome {
    let mut cmd = sensitive_command("sh");
    // 在執行單元目錄執行（D-284）；行程目錄不再隨 EnterWorktree 改變。
    if let Ok(dir) = oh_my_moda_agent::exec_cwd::current() {
        cmd.current_dir(dir);
    }
    cmd.arg("-c")
        .arg(command)
        .env("COLUMNS", size.0.to_string())
        .env("LINES", size.1.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    oh_my_moda_config::env::subprocess::mark_agent_child(&mut cmd); // SA-444
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return ExecOutcome::Failed(format!("spawn: {e}")),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let payload = stdin_json.as_bytes().to_vec();
        // 腳本不讀 stdin 時寫入可能阻塞；放在獨立執行緒，EPIPE 忽略。
        thread::spawn(move || {
            let _ = stdin.write_all(&payload);
        });
    }
    let stdout_rx = spawn_reader(child.stdout.take(), limits.max_bytes);
    let stderr_rx = spawn_reader(child.stderr.take(), limits.max_bytes);
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(e) => {
                kill_group(&mut child);
                return ExecOutcome::Failed(format!("wait: {e}"));
            }
        }
        if cancel() {
            kill_group(&mut child);
            return ExecOutcome::Cancelled;
        }
        if start.elapsed() >= limits.timeout {
            kill_group(&mut child);
            return ExecOutcome::TimedOut;
        }
        thread::sleep(Duration::from_millis(10));
    };
    // 背景子行程可能仍握著 stdout；最多再等到逾時為止，不讓 worker 卡住。
    let remaining = limits.timeout.saturating_sub(start.elapsed()).max(Duration::from_millis(50));
    let stdout = stdout_rx.recv_timeout(remaining).unwrap_or_default();
    if let Ok(err) = stderr_rx.recv_timeout(Duration::from_millis(50)) {
        if !err.is_empty() {
            tracing::debug!(target: "statusline", "stderr: {}", String::from_utf8_lossy(&err));
        }
    }
    if !status.success() {
        return ExecOutcome::Failed(format!("exit status {status}"));
    }
    ExecOutcome::Output(String::from_utf8_lossy(&stdout).into_owned())
}

/// 讀取 pipe 至 EOF；只保留前 `max` bytes，其餘讀出後丟棄（避免寫端阻塞）。
pub(super) fn spawn_reader<R: Read + Send + 'static>(src: Option<R>, max: usize) -> mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut kept = Vec::new();
        if let Some(mut src) = src {
            let mut buf = [0u8; 8192];
            while let Ok(n) = src.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let room = max.saturating_sub(kept.len());
                kept.extend_from_slice(&buf[..n.min(room)]);
            }
        }
        let _ = tx.send(kept);
    });
    rx
}

/// 終止腳本與其 process group（`sh -c` 底下的 `sleep` 等子行程一併終止）。
pub(super) fn kill_group(child: &mut Child) {
    #[cfg(unix)]
    unsafe {
        libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL);
    }
    let _ = child.kill();
    let _ = child.wait();
}
