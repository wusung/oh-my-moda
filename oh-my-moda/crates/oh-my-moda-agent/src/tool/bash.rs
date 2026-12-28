use crate::tool::{sandbox, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use oh_my_moda_config::shell;
use tokio::io::AsyncRead;

mod about;
mod background;
mod capture;
mod exit_meaning;
mod limits;
mod output;
mod proc_group;
mod tasks;
mod time_limit;

pub(crate) use background::{running_in, Task};
pub(crate) use output::Finished;
pub(crate) use tasks::{
    current_starter, make_task_id, output_path, tasks_dir, register, with_subagent_starter,
    OUTPUT_LIMIT_BYTES, Starter,
};
pub(crate) use time_limit::{resolve, BackgroundTimeLimit};

/// 執行 Bash 命令的工具；給模型的說明見 `about`。
pub struct BashTool {
    /// D-063：目前會話 id；設定時以 `Command::env` 匯出 `OMMD_SESSION_ID` 給子程序。
    session_id: Option<String>,
    /// FR-021-07／AC-021-10：裸模式時 Bash 只接受 command／dangerouslyDisableSandbox／description／timeout，
    /// 傳 `run_in_background` 會回 InputValidationError。
    bare: bool,
    /// SA-191：背景任務輸出檔所在目錄（`None` 表示用程序臨時目錄）。
    tasks_dir: Option<PathBuf>,
    /// SA-191：無人值守會話（-p / CI / SDK），套用背景時限分級。
    unattended: bool,
    /// SA-191：純文字 prompt（-p 文字輸入），套用 10 分鐘預設時限。
    text_prompt: bool,
}

/// D-063：子程序可讀到目前會話 id 的環境變數名稱（與 `ommd usage`、todowrite 一致）。
pub const SESSION_ID_ENV: &str = "OMMD_SESSION_ID";

/// Default timeout for bash commands, per NFL-001.01.
const DEFAULT_BASH_TIMEOUT_SECS: u64 = 30;

/// Resolve the bash command timeout in seconds.
///
/// Reads `OMMD_BASH_TIMEOUT_SECS` (legacy `OMD_BASH_TIMEOUT_SECS` honored with a warning); unset, unparsable, or `0` falls back to
/// [`DEFAULT_BASH_TIMEOUT_SECS`] (30s, per NFL-001.01). A parsed value >= 1
/// is used as-is (no upper cap). Invalid or zero values print a single-line
/// warning to stderr.
fn bash_timeout_secs() -> u64 {
    let raw = match oh_my_moda_config::env::lookup_env("OMMD_BASH_TIMEOUT_SECS") {
        Some(v) => v,
        None => return DEFAULT_BASH_TIMEOUT_SECS,
    };
    match raw.parse::<u64>() {
        Ok(v) if v >= 1 => v,
        _ => {
            let shown = raw.replace(['\n', '\r'], " ");
            eprintln!("warning: invalid OMMD_BASH_TIMEOUT_SECS=\"{shown}\"; falling back to 30s");
            oh_my_moda_config::terminal_output::note();
            DEFAULT_BASH_TIMEOUT_SECS
        }
    }
}

impl BashTool {
    pub fn new() -> Self {
        Self { session_id: None, bare: false, tasks_dir: None, unattended: false, text_prompt: false }
    }

    /// D-063：綁定目前會話；子程序環境帶 `OMMD_SESSION_ID=<session_id>`。
    pub fn with_session_id(session_id: impl Into<String>) -> Self {
        Self { session_id: Some(session_id.into()), bare: false, tasks_dir: None, unattended: false, text_prompt: false }
    }

    /// FR-021-07／AC-021-10：標記為裸模式，拒絕 `run_in_background`。
    pub fn with_bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// SA-191：設定背景任務輸出檔所在目錄（`None` 表示用程序臨時目錄，結束後刪除）。
    pub fn with_tasks_dir(mut self, dir: PathBuf) -> Self {
        self.tasks_dir = Some(dir);
        self
    }

    /// SA-191：標記為無人值守會話（`-p`／CI／SDK），套用背景時限分級（30 分鐘預設）。
    pub fn with_unattended(mut self, unattended: bool) -> Self {
        self.unattended = unattended;
        self
    }

    /// SA-191：標記為純文字 prompt（`-p` 文字輸入），套用 10 分鐘預設時限。
    pub fn with_text_prompt(mut self, text_prompt: bool) -> Self {
        self.text_prompt = text_prompt;
        self
    }

    /// SA-191：背景執行命令。spawn 行程群組，輸出寫入輸出檔，立即回傳 `{task_id, output_file}`。
    pub(crate) async fn invoke_background(&self, command: &str, args: Value) -> anyhow::Result<Value> {
        let timeout_ms = args.get("timeout").and_then(|v| v.as_u64());
        let limit = time_limit::resolve(self.unattended, self.text_prompt, timeout_ms);

        let task_id = tasks::make_task_id();
        let output_file = self.output_file_for(&task_id)?;
        let (shared_file, total) = self.open_output_file(&output_file)?;

        let (mut child, pgid) = self.spawn_background(command)?;

        // 登記任務。
        let cwd = crate::exec_cwd::current()
            .ok()
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
        let entry = tasks::Entry {
            task_id: task_id.clone(),
            pgid,
            command: command.to_string(),
            description: args.get("description").and_then(|v| v.as_str()).map(|s| s.to_string()),
            started_at: std::time::SystemTime::now(),
            status: tasks::Status::Running,
            exit_code: None,
            stop_reason: None,
            output_file: output_file.clone(),
            cwd,
            starter: tasks::current_starter(),
        };
        register(entry).map_err(|e| anyhow::anyhow!("{e}"))?;

        // 背景監控：讀 stdout/stderr 寫入共享檔案，累計總 bytes，超過 1 GiB 則停止行程群組。
        let pgid_for_monitor = pgid;
        let limit_bytes = tasks::OUTPUT_LIMIT_BYTES;
        let task_id_for_monitor = task_id.clone();
        self.spawn_reader(
            child.stdout.take().ok_or_else(|| anyhow::anyhow!("無法取得 stdout 管線"))?,
            Arc::clone(&shared_file),
            Arc::clone(&total),
            pgid_for_monitor,
            limit_bytes,
            task_id_for_monitor.clone(),
        );
        self.spawn_reader(
            child.stderr.take().ok_or_else(|| anyhow::anyhow!("無法取得 stderr 管線"))?,
            Arc::clone(&shared_file),
            total,
            pgid_for_monitor,
            limit_bytes,
            task_id_for_monitor,
        );

        // 等候行程退出並標記狀態。
        let task_id_for_exit = task_id.clone();
        tokio::task::spawn(async move {
            let _ = child.wait().await;
            tasks::mark_exited(&task_id_for_exit, None);
        });

        // 套用背景時限。
        if let Some(ms) = limit.limit_ms {
            let task_id_for_limit = task_id.clone();
            let pgid_for_limit = pgid;
            tokio::task::spawn(async move {
                tokio::time::sleep(Duration::from_millis(ms)).await;
                let _ = proc_group::stop_group(pgid_for_limit).await;
                tasks::mark_stopped(&task_id_for_limit, "背景命令達到時限，已停止");
            });
        }

        Ok(json!({
            "task_id": task_id,
            "output_file": output_file.to_string_lossy(),
        }))
    }

    /// 輸出檔路徑；有 tasks_dir 時放其下，否則放程序臨時目錄。
    fn output_file_for(&self, task_id: &str) -> anyhow::Result<PathBuf> {
        match &self.tasks_dir {
            Some(dir) => {
                let task_dir = tasks::tasks_dir(dir);
                std::fs::create_dir_all(&task_dir)
                    .map_err(|e| anyhow::anyhow!("無法建立 tasks 目錄: {e}"))?;
                Ok(tasks::output_path(dir, task_id))
            }
            None => Ok(std::env::temp_dir().join(format!("{task_id}.out"))),
        }
    }

    /// 建立輸出檔（0600）與共享累計計數器。
    fn open_output_file(&self, output_file: &Path) -> anyhow::Result<(Arc<tokio::sync::Mutex<std::fs::File>>, Arc<AtomicU64>)> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(output_file)
            .map_err(|e| anyhow::anyhow!("無法開啟輸出檔 {output_file:?}: {e}"))?;
        Ok((Arc::new(tokio::sync::Mutex::new(file)), Arc::new(AtomicU64::new(0))))
    }

    /// spawn 背景命令，以行程群組執行，回傳 (Child, pgid)。
    fn spawn_background(&self, command: &str) -> anyhow::Result<(tokio::process::Child, u32)> {
        let cwd = crate::exec_cwd::current().ok();
        let (mut cmd, _sandbox) = sandbox::shell_command(command)?;
        if let Some(dir) = &cwd {
            cmd.current_dir(dir);
        }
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
        if let Some(id) = &self.session_id {
            cmd.env(SESSION_ID_ENV, id);
        }
        let mut child = cmd.spawn()
            .map_err(|e| anyhow::anyhow!("無法啟動背景命令 `{command}`: {e}"))?;
        let pgid = child.id().unwrap_or(0);
        Ok((child, pgid))
    }

    /// 讀一個串流並寫入共享檔案，累計總 bytes；超過上限則停止行程群組。
    fn spawn_reader<S: AsyncRead + Send + Unpin + 'static>(
        &self,
        stream: S,
        file: Arc<tokio::sync::Mutex<std::fs::File>>,
        total: Arc<AtomicU64>,
        pgid_for_monitor: u32,
        limit_bytes: u64,
        task_id_for_monitor: String,
    ) {
        tokio::task::spawn(async move {
            use tokio::io::AsyncReadExt as _;
            let mut buf = vec![0u8; 64 * 1024];
            let mut stream = stream;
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
                            let _ = proc_group::stop_group(pgid_for_monitor).await;
                            let _ = tasks::mark_stopped(&task_id_for_monitor, "輸出超過 1 GiB 上限，已停止命令");
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
    }
}

#[async_trait]
impl Tool for BashTool {
    fn name(&self) -> String {
        "bash".to_string()
    }

    fn description(&self) -> String {
        about::description(shell::current().kind()).to_string()
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": about::command(shell::current().kind())
                },
                "run_in_background": {
                    "type": "boolean",
                    "description": "When true, run the command in the background and return immediately with a `task_id` and `output_file`; the model can read the output file to check progress."
                },
                "timeout": {
                    "type": "number",
                    "description": "Background timeout in milliseconds (maximum 2 hours). Only applies when `run_in_background` is true. Foreground timeout is unchanged (OMMD_BASH_TIMEOUT_SECS)."
                }
            },
            "required": ["command"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        // FR-021-10／AC-021-10：裸模式下 Bash 不接受 run_in_background / timeout。
        if self.bare && (args.get("run_in_background").is_some() || args.get("timeout").is_some()) {
            return Err(anyhow::anyhow!("An unexpected parameter `run_in_background` was provided"));
        }
        let command = args.get("command")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'command' for bash tool"))?
            .to_string();

        if command.trim().is_empty() {
            return Err(anyhow::anyhow!("Empty command"));
        }

        // SA-191：背景執行立即回傳 task_id 與輸出檔，不等候命令結束。
        if args.get("run_in_background").and_then(|v| v.as_bool()).unwrap_or(false) {
            return self.invoke_background(&command, args).await;
        }

        // Execute the command line through bash (REQ-320; `sh` when there is no
        // bash), matching Claude Code: pipes, redirects, `&&`/`||`/`;`,
        // quoting, variable expansion and command substitution are all handled
        // by the shell. The permission gate (deny/ask/allow) runs upstream in
        // the agent loop on the raw command string *before* this tool is
        // invoked and reads it with the grammar of the same shell
        // (`shell::current().kind()`), so this does not widen permissions.
        // D-051: the command runs in its own process group; on timeout the
        // whole tree (shell and grandchildren such as `cargo test`) is killed,
        // matching Claude Code. See bash/proc_group.rs.
        // Default is 30 seconds per NFL-001.01; OMMD_BASH_TIMEOUT_SECS may
        // override it (e.g. for cold `cargo build --workspace` runs).
        // REQ-073：沙箱啟用時改在 bwrap 內執行；`sandbox` 須活到命令結束。
        // D-284：命令在呼叫者執行單元的目錄執行，不依賴行程目錄。
        let cwd = crate::exec_cwd::current().ok();
        let (mut cmd, sandbox) = sandbox::shell_command(&command)?;
        if let Some(dir) = &cwd {
            cmd.current_dir(dir);
        }
        // 金鑰與會改變 shell 行為的變數已由 `config::shell` 移除（D-116、FR-320-04）。
        let mut cmd = tokio::process::Command::from(cmd);
        // REQ-197-06(b)：子程序 env 注入 OMMD_SCRATCHPAD_DIR。
        if let Ok(dir) = std::env::var("OMMD_SCRATCHPAD_DIR") {
            cmd.env("OMMD_SCRATCHPAD_DIR", dir);
        }
        // D-063：子程序 env 匯出目前會話 id（不改本行程環境）。
        if let Some(id) = &self.session_id {
            cmd.env(SESSION_ID_ENV, id);
        }
        let output =
            proc_group::output_with_timeout(cmd, Duration::from_secs(bash_timeout_secs())).await?;
        background::note(output.group, cwd, &command);
        let note = sandbox.and_then(|s| s.finish(&output));
        let mut result = output.into_result(&command)?;
        if let Some(note) = note {
            result["note"] = json!(note);
        }
        Ok(result)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // These cases mutate the shared OMMD_BASH_TIMEOUT_SECS env var, so they all
    // run inside a single test to avoid concurrent-env races (same idiom as
    // history.rs::budget_env_resolution). SAFETY: no other test in this binary
    // reads or writes OMMD_BASH_TIMEOUT_SECS.
    #[tokio::test]
    async fn bash_timeout_env_resolution_and_enforcement() {
        let prev = std::env::var("OMMD_BASH_TIMEOUT_SECS").ok();
        unsafe {
            // Unset -> default 30
            std::env::remove_var("OMMD_BASH_TIMEOUT_SECS");
            assert_eq!(bash_timeout_secs(), 30);

            // Valid override
            std::env::set_var("OMMD_BASH_TIMEOUT_SECS", "120");
            assert_eq!(bash_timeout_secs(), 120);

            // Zero -> default 30
            std::env::set_var("OMMD_BASH_TIMEOUT_SECS", "0");
            assert_eq!(bash_timeout_secs(), 30);

            // Unparsable -> default 30
            std::env::set_var("OMMD_BASH_TIMEOUT_SECS", "abc");
            assert_eq!(bash_timeout_secs(), 30);

            // Empty -> default 30
            std::env::set_var("OMMD_BASH_TIMEOUT_SECS", "");
            assert_eq!(bash_timeout_secs(), 30);

            // 1s timeout: `sleep 2` must be cut short with an error
            std::env::set_var("OMMD_BASH_TIMEOUT_SECS", "1");
            assert_eq!(bash_timeout_secs(), 1);
            let tool = BashTool::new();
            let start = std::time::Instant::now();
            let result = tool.invoke(json!({"command": "sleep 2"})).await;
            let elapsed = start.elapsed();
            assert!(
                result.is_err(),
                "expected timeout error, got: {result:?}"
            );
            assert!(
                elapsed < Duration::from_secs(2),
                "expected timeout before sleep finished, elapsed: {elapsed:?}"
            );

            // Restore prior state
            match prev {
                Some(v) => std::env::set_var("OMMD_BASH_TIMEOUT_SECS", v),
                None => std::env::remove_var("OMMD_BASH_TIMEOUT_SECS"),
            }
        }
    }
}
