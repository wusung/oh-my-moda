//! 背景命令的 spawn（SA-191；lead 督導 1、6）。
//!
//! spawn 後交給 [`super::adopt`] 接手（監控結束或到期）；輸出由 [`super::pipes`]
//! 寫入輸出檔。`SandboxRun` 由監控 task 持有，活到命令結束再 drop（裁決 9）。

use crate::tool::bash::adopt;
use crate::tool::bash::capture::Limits;
use crate::tool::bash::pipes::{self, Shared, SharedFile, Sink};
use crate::tool::bash::tasks::{self, Starter};
use crate::tool::bash::time_limit::BackgroundTimeLimit;
use crate::tool::output_limit::cleanup;
use crate::tool::sandbox::SandboxRun;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use tokio::process::Child;

/// 啟動背景命令並交給監控 task；立即回傳 `{task_id, output_file}`，不等候命令結束。
///
/// `tasks_dir` 為 `None` 時輸出檔放程序臨時目錄。`SandboxRun` 由監控 task
/// 持有，活到命令結束（lead 督導 6）。`session_id` 透過 `OMMD_SESSION_ID`
/// 匯出給子程序（D-063）。`output_limit_bytes` 來自 `BashTool.output_limit` 欄位（預設 1 GiB），
/// 不從模型參數讀，避免模型自行調高繞過上限。
pub(crate) async fn spawn_background(
    command: String,
    unsandboxed: bool,
    tasks_dir: Option<PathBuf>,
    task_id: String,
    limit: BackgroundTimeLimit,
    starter: Starter,
    session_id: Option<&str>,
    description: Option<String>,
    output_limit_bytes: u64,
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
        detached: false,
    };
    let entry_cwd = entry.cwd.clone();
    if let Err(e) = tasks::register(entry) {
        let _ = std::fs::remove_file(&output_file);
        return Err(anyhow::anyhow!("{e}"));
    }

    let (mut child, sandbox, pgid) = match spawn_child_with_group(&command, &entry_cwd, session_id, unsandboxed) {
        Ok((child, sandbox, pgid)) => (child, sandbox, pgid),
        Err(e) => {
            tasks::remove_entry(&task_id);
            let _ = std::fs::remove_file(&output_file);
            return Err(e);
        }
    };
    start_output(&mut child, shared_file, pgid, output_limit_bytes, &task_id);
    adopt::adopt(child, sandbox, pgid, limit.limit_ms, &task_id);

    Ok(json!({
        "task_id": task_id,
        "output_file": output_file.to_string_lossy(),
        "message": format!("Background command started. Its output is written to {}. You are notified when it finishes, so do not poll the file or sleep to wait for it.", output_file.to_string_lossy()),
    }))
}

/// 兩個串流都直接寫入輸出檔（背景啟動時沒有前景階段）。
fn start_output(child: &mut Child, file: SharedFile, pgid: u32, output_limit_bytes: u64, task_id: &str) {
    let shared = Shared::new(pgid, task_id.to_string(), Limits::default(), output_limit_bytes);
    let out = pipes::slot(Sink::File(Arc::clone(&file)));
    let err = pipes::slot(Sink::File(file));
    // 背景的讀取 task 不隨任何 future 結束：解除守衛（若直接 drop 會 abort 讀取 task）。
    pipes::start_pumps(child, out, err, &shared).release();
}

/// 根據是否有 session 目錄決定輸出檔路徑並建立父目錄（目錄 0700；lead 督導 10）。
pub(super) fn output_path_for(tasks_dir: &Option<PathBuf>, task_id: &str) -> anyhow::Result<PathBuf> {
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
pub(super) fn open_output_file(output_file: &PathBuf) -> anyhow::Result<SharedFile> {
    let mut builder = std::fs::OpenOptions::new();
    builder.create(true).truncate(true).write(true);
    #[cfg(unix)]
    builder.mode(0o600);
    let file = builder
        .open(output_file)
        .map_err(|e| anyhow::anyhow!("無法開啟輸出檔 {output_file:?}: {e}"))?;
    Ok(Arc::new(std::sync::Mutex::new(file)))
}

/// spawn 子程序並回傳 (Child, SandboxRun, pgid)。spawn 失敗由呼叫端負責釋放名額。
fn spawn_child_with_group(
    command: &str,
    cwd: &std::path::Path,
    session_id: Option<&str>,
    unsandboxed: bool,
) -> anyhow::Result<(Child, Option<SandboxRun>, u32)> {
    let (mut child, sandbox) = spawn_child(command, cwd, session_id, unsandboxed)?;
    let pgid = child.id().unwrap_or(0);
    Ok((child, sandbox, pgid))
}

/// spawn 子程序，以行程群組執行；回傳 (Child, SandboxRun)。
fn spawn_child(
    command: &str,
    cwd: &std::path::Path,
    session_id: Option<&str>,
    unsandboxed: bool,
) -> anyhow::Result<(Child, Option<SandboxRun>)> {
    let (mut cmd, sandbox) = crate::tool::sandbox::without_asking(|| crate::tool::sandbox::shell_command(command, unsandboxed))?;
    cmd.current_dir(cwd);
    let mut cmd = tokio::process::Command::from(cmd);
    // SA-333：唯讀的 git 不搶索引鎖（FR-304-13）
    super::git_locks::set(&mut cmd);
    oh_my_moda_config::env::subprocess::mark_agent_child(cmd.as_std_mut()); // SA-444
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
