//! 背景命令的 spawn 與監控（SA-191；lead 督導 1、6）。
//!
//! 以 `tokio::select!` 等「命令結束／到期」，先發生者決定結果；
//! 命令結束後不再對舊 pgid 送訊號，避免誤殺無關行程。`SandboxRun` 移進
//! 監控 task，活到命令結束再 drop（裁決 9）。

use crate::tool::bash::proc_group;
use crate::tool::bash::tasks::{self, Starter};
use crate::tool::bash::time_limit::BackgroundTimeLimit;
use crate::tool::output_limit::cleanup;
use crate::tool::sandbox::SandboxRun;
use serde_json::{json, Value};
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use tokio::io::AsyncRead;
use tokio::process::Child;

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
    description: Option<String>,
) -> anyhow::Result<Value> {
    let cwd = crate::exec_cwd::current()
        .ok()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    let output_file = output_path_for(&tasks_dir, &task_id)?;

    // 沒有 session 目錄時，輸出檔在行程結束時才清理（lead 督導 B9）。
    if tasks_dir.is_none() {
        cleanup::register(&output_file);
    }

    // lead 督導 A-7：先開檔，再 register，最後 spawn；任何一步失敗都釋放名額。
    let shared_file = open_output_file(&output_file)?;

    let entry = tasks::Entry {
        task_id: task_id.clone(),
        pgid: 0,
        group_alive: true,
        command: command.clone(),
        description,
        started_at: std::time::SystemTime::now(),
        status: tasks::Status::Running,
        exit_code: None,
        stop_reason: None,
        output_file: output_file.clone(),
        cwd,
        starter,
        notified: false,
    };
    let entry_cwd = entry.cwd.clone();
    if let Err(e) = tasks::register(entry) {
        let _ = std::fs::remove_file(&output_file);
        return Err(anyhow::anyhow!("{e}"));
    }

    let (mut child, sandbox, pgid) = match spawn_child_with_group(&command, &entry_cwd, session_id) {
        Ok((child, sandbox, pgid)) => (child, sandbox, pgid),
        Err(e) => {
            tasks::remove_entry(&task_id);
            let _ = std::fs::remove_file(&output_file);
            return Err(e);
        }
    };
    tasks::set_pgid(&task_id, pgid);
    cleanup::register_pgid(pgid);

    stream_output_to_file(
        &mut child,
        Arc::clone(&shared_file),
        pgid,
        OUTPUT_LIMIT_BYTES,
        &task_id,
    )
    .await;

    monitor_child(
        child,
        sandbox,
        pgid,
        limit.limit_ms,
        &task_id,
    )
    .await;

    Ok(json!({
        "task_id": task_id,
        "output_file": output_file.to_string_lossy(),
        "message": format!("Background command started. Read output file {} for progress.", output_file.to_string_lossy()),
    }))
}

/// 根據是否有 session 目錄決定輸出檔路徑並建立父目錄（目錄 0700；lead 督導 10）。
fn output_path_for(tasks_dir: &Option<PathBuf>, task_id: &str) -> anyhow::Result<PathBuf> {
    match tasks_dir {
        Some(dir) => {
            let task_dir = tasks::tasks_dir(dir);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::DirBuilder::new()
                    .recursive(true)
                    .mode(0o700)
                    .create(&task_dir)
                    .map_err(|e| anyhow::anyhow!("無法建立 tasks 目錄: {e}"))?;
            }
            #[cfg(not(unix))]
            {
                std::fs::create_dir_all(&task_dir)
                    .map_err(|e| anyhow::anyhow!("無法建立 tasks 目錄: {e}"))?;
            }
            Ok(tasks::output_path(dir, task_id))
        }
        None => Ok(std::env::temp_dir().join(format!("{task_id}.out"))),
    }
}

/// 開啟輸出檔（0600），回傳共享檔案。
fn open_output_file(output_file: &PathBuf) -> anyhow::Result<Arc<tokio::sync::Mutex<std::fs::File>>> {
    let mut builder = std::fs::OpenOptions::new();
    builder.create(true).truncate(true).write(true);
    #[cfg(unix)]
    builder.mode(0o600);
    let file = builder
        .open(output_file)
        .map_err(|e| anyhow::anyhow!("無法開啟輸出檔 {output_file:?}: {e}"))?;
    Ok(Arc::new(tokio::sync::Mutex::new(file)))
}

/// spawn 子程序並回傳 (Child, SandboxRun, pgid)。spawn 失敗由呼叫端負責釋放名額。
fn spawn_child_with_group(
    command: &str,
    cwd: &std::path::Path,
    session_id: Option<&str>,
) -> anyhow::Result<(Child, Option<SandboxRun>, u32)> {
    let (mut child, sandbox) = spawn_child(command, cwd, session_id)?;
    let pgid = child.id().unwrap_or(0);
    Ok((child, sandbox, pgid))
}

/// 讀 stdout/stderr 寫入共享檔案，累計總 bytes；超過上限則停止行程群組。
async fn stream_output_to_file(
    child: &mut Child,
    shared_file: Arc<tokio::sync::Mutex<std::fs::File>>,
    pgid: u32,
    limit_bytes: u64,
    task_id: &str,
) {
    let total = Arc::new(AtomicU64::new(0));

    if let Some(stdout) = child.stdout.take() {
        read_stream(stdout, Arc::clone(&shared_file), Arc::clone(&total), pgid, limit_bytes, task_id.to_string());
    }
    if let Some(stderr) = child.stderr.take() {
        read_stream(stderr, shared_file, total, pgid, limit_bytes, task_id.to_string());
    }

    let _ = (pgid, limit_bytes);
}

/// 讀 stdout/stderr 寫入共享檔案，累計總 bytes；超過上限則停止行程群組。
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
                        tasks::mark_stopping(&task_id, tasks::StopReason::OutputLimit);
                        let _ = proc_group::stop_group(pgid).await;
                        let _ = tasks::mark_stopped(&task_id, tasks::StopReason::OutputLimit);
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
}

/// 監控子程序結束或到期，先發生者決定結果（lead 督導 1）。
async fn monitor_child(
    mut child: Child,
    sandbox: Option<SandboxRun>,
    pgid: u32,
    limit_ms: Option<u64>,
    task_id: &str,
) {
    let task_id_w = task_id.to_string();
    let pgid_w = pgid;
    let sandbox_w = sandbox;
    tokio::task::spawn(async move {
        let deadline = limit_ms.map(|ms| tokio::time::Instant::now() + Duration::from_millis(ms));
        let expired = async {
            match deadline {
                Some(at) => tokio::time::sleep_until(at).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            status = child.wait() => tasks::mark_exited(&task_id_w, status.ok().and_then(|s| s.code())),
            _ = expired => {
                tasks::mark_stopping(&task_id_w, tasks::StopReason::Timeout);
                proc_group::terminate_tree(pgid_w, &mut child).await;
                tasks::mark_stopped(&task_id_w, tasks::StopReason::Timeout);
            }
        }
        // shell 已結束，孫行程可能還在同一群組：看到清空或到期為止（T5）。
        while proc_group::is_running(pgid_w) {
            if deadline.is_some_and(|at| tokio::time::Instant::now() >= at) {
                proc_group::stop_group(pgid_w).await;
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        tasks::set_group_alive(&task_id_w, false);
        cleanup::unregister_pgid(pgid_w);
        drop(sandbox_w); // 沙箱活到命令結束再釋放
        // lead 督導 A-6：暫存輸出檔不在命令結束時刪除，改在會話結束時清理。
    });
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
    // SA-333：唯讀的 git 不搶索引鎖（FR-304-13）
    super::git_locks::set(&mut cmd);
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
    let child = cmd.spawn()
        .map_err(|e| anyhow::anyhow!("無法啟動背景命令 `{command}`: {e}"))?;
    Ok((child, sandbox))
}
