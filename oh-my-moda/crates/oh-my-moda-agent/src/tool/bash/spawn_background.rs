//! 背景命令的 spawn 與監控（SA-191；lead 督導 1、6）。
//!
//! 以 `futures::future::either` 等「命令結束／到期」，先發生者決定結果；
//! 命令結束後不再對舊 pgid 送訊號，避免誤殺無關行程。`SandboxRun` 移進
//! 監控 task，活到命令結束再 drop（裁決 9）。

use crate::tool::bash::proc_group;
use crate::tool::bash::tasks::{self, Starter};
use crate::tool::bash::time_limit::BackgroundTimeLimit;
use crate::tool::sandbox::SandboxRun;
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use tokio::io::{AsyncRead, AsyncReadExt};
use std::process::Stdio;
use tokio::process::{Child, Command};

/// 單一輸出檔上限：1 GiB（與 tasks::OUTPUT_LIMIT_BYTES 同值）。
const OUTPUT_LIMIT_BYTES: u64 = tasks::OUTPUT_LIMIT_BYTES;

/// 啟動背景命令並啟動監控 task；立即回傳 `{task_id, output_file}`，不等候命令結束。
///
/// `tasks_dir` 為 `None` 時輸出檔放程序臨時目錄。`SandboxRun` 由監控 task
/// 持有，活到命令結束（lead 督導 6）。`session_id` 透過 `OMMD_SESSION_ID`
/// 匯出給子程序（D-063）。
pub(crate) async fn spawn_background(
    command: String,
    tasks_dir: Option<PathBuf>,
    task_id: String,
    limit: BackgroundTimeLimit,
    starter: Starter,
    session_id: Option<&str>,
) -> anyhow::Result<Value> {
    let cwd = crate::exec_cwd::current()
        .ok()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());

    let is_temp = tasks_dir.is_none();
    let output_file = match &tasks_dir {
        Some(dir) => {
            let task_dir = tasks::tasks_dir(dir);
            std::fs::create_dir_all(&task_dir)
                .map_err(|e| anyhow::anyhow!("無法建立 tasks 目錄: {e}"))?;
            tasks::output_path(dir, &task_id)
        }
        None => std::env::temp_dir().join(format!("{task_id}.out")),
    };

    // lead 督導 7：spawn 前先保留名額（以 pgid=0 佔位 Running entry）。
    let entry = tasks::Entry {
        task_id: task_id.clone(),
        pgid: 0,
        command: command.clone(),
        description: None,
        started_at: std::time::SystemTime::now(),
        status: tasks::Status::Running,
        exit_code: None,
        stop_reason: None,
        output_file: output_file.clone(),
        cwd: cwd.clone(),
        starter,
        notified: false,
    };
    tasks::register(entry).map_err(|e| anyhow::anyhow!("{e}"))?;

    //  spawn 失敗時釋放名額。
    let spawn_result = spawn_child(&command, &cwd, session_id);
    let (mut child, sandbox) = match spawn_result {
        Ok((child, sandbox)) => (child, sandbox),
        Err(e) => {
            tasks::remove_entry(&task_id);
            return Err(e);
        }
    };
    let pgid = child.id().unwrap_or(0);
    tasks::set_pgid(&task_id, pgid);

    let total = Arc::new(AtomicU64::new(0));

    let file = {
        let mut builder = std::fs::OpenOptions::new();
        builder.create(true).truncate(true).write(true);
        if cfg!(unix) {
            builder.mode(0o600);
        }
        builder.open(&output_file)
            .map_err(|e| anyhow::anyhow!("無法開啟輸出檔 {output_file:?}: {e}"))?
    };
    let shared_file = Arc::new(tokio::sync::Mutex::new(file));

    let limit_ms = limit.limit_ms;
    let pgid_m = pgid;
    let limit_bytes = OUTPUT_LIMIT_BYTES;
    let file_out = Arc::clone(&shared_file);
    let total_out = Arc::clone(&total);
    let task_id_out = task_id.clone();

    // 讀 stdout/stderr 寫入共享檔案，累計總 bytes；超過上限則停止行程群組。
    fn read_stream<S: AsyncRead + Send + Unpin + 'static>(
        stream: S,
        file: Arc<tokio::sync::Mutex<std::fs::File>>,
        total: Arc<AtomicU64>,
        pgid: u32,
        limit_bytes: u64,
        task_id: String,
    ) {
        tokio::task::spawn(async move {
            use tokio::io::AsyncReadExt as _;
            let mut stream = stream;
            let mut buf = vec![0u8; 64 * 1024];
            loop {
                match stream.read(&mut buf).await {
                    Ok(0) => break,
                    Ok(n) => {
                        let mut f = file.lock().await;
                        let _ = f.write_all(&buf[..n]);
                        let _ = f.flush();
                        drop(f);
                        let prev = total.fetch_add(n as u64, Ordering::Relaxed);
                        if prev + n as u64 > limit_bytes {
                            let _ = proc_group::stop_group(pgid).await;
                            let _ =
                                tasks::mark_stopped(&task_id, "輸出超過 1 GiB 上限，已停止命令");
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
    }

    let stdout = child.stdout.take().ok_or_else(|| anyhow::anyhow!("無法取得 stdout 管線"))?;
    let stderr = child.stderr.take().ok_or_else(|| anyhow::anyhow!("無法取得 stderr 管線"))?;
    read_stream(stdout, file_out, total_out, pgid_m, limit_bytes, task_id_out.clone());
    read_stream(stderr, Arc::clone(&shared_file), total, pgid_m, limit_bytes, task_id_out);

    // 監控 task：等「命令結束／到期」，先發生者決定（lead 督導 1）。
    let task_id_w = task_id.clone();
    let pgid_w = pgid;
    let sandbox_w = sandbox;
    let output_file_w = output_file.clone();
    let is_temp_w = is_temp;
    tokio::task::spawn(async move {
        match limit_ms {
            Some(ms) => {
                tokio::select! {
                    code = async { child.wait().await.ok().and_then(|s| s.code()) } => {
                        // 子程序已結束：不再送訊號（避免誤殺重用 pgid 的行程）。
                        tasks::mark_exited(&task_id_w, code);
                    }
                    _ = tokio::time::sleep(Duration::from_millis(ms)) => {
                        let _ = proc_group::stop_group(pgid_w).await;
                        tasks::mark_stopped(&task_id_w, "背景命令達到時限，已停止");
                    }
                }
            }
            None => {
                let code = child.wait().await.ok().and_then(|s| s.code());
                tasks::mark_exited(&task_id_w, code);
            }
        }
        drop(sandbox_w); // 沙箱活到命令結束再釋放
        // lead 督導 11：沒有 session 目錄時的暫存輸出檔，命令結束後刪除。
        if is_temp_w {
            let _ = std::fs::remove_file(&output_file_w);
        }
    });

    Ok(json!({
        "task_id": task_id,
        "output_file": output_file.to_string_lossy(),
    }))
}

/// spawn 子程序，以行程群組執行；回傳 (Child, SandboxRun)。
fn spawn_child(
    command: &str,
    cwd: &std::path::Path,
    session_id: Option<&str>,
) -> anyhow::Result<(Child, Option<SandboxRun>)> {
    let (mut cmd, sandbox) = crate::tool::sandbox::shell_command(command)?;
    cmd.current_dir(cwd);
    let mut cmd = tokio::process::Command::from(cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    cmd.process_group(0);
    // REQ-197-06(b)：子程序 env 注入 OMMD_SCRATCHPAD_DIR。
    if let Ok(dir) = std::env::var("OMMD_SCRATCHPAD_DIR") {
        cmd.env("OMMD_SCRATCHPAD_DIR", dir);
    }
    // D-063：子程序 env 匯出目前會話 id（不改本行程環境）。
    if let Some(id) = session_id {
        cmd.env(crate::tool::bash::SESSION_ID_ENV, id);
    }
    let mut child = cmd.spawn()
        .map_err(|e| anyhow::anyhow!("無法啟動背景命令 `{command}`: {e}"))?;
    Ok((child, sandbox))
}

