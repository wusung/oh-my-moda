use crate::tool::{sandbox, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use oh_my_moda_config::shell;

mod about;
mod adopt;
mod background;
mod capture;
mod exit_meaning;
mod git_locks;
mod limits;
pub mod memory_limit;
mod migrate;
mod output;
mod pipes;
pub(crate) mod proc_group;
#[cfg(unix)]
pub(crate) mod proc_tree;
mod spawn_background;
pub mod tasks;
mod time_limit;

pub(crate) use background::{running_in, Task};
pub(crate) use exit_meaning::is_valid as exit_is_valid;
pub(crate) use output::{limit_text, Finished};
pub(crate) use spawn_background::spawn_background;
pub(crate) use tasks::{
    current_starter, make_task_id, output_path, tasks_dir, register, with_subagent_starter,
    Starter,
};
pub(crate) use time_limit::{resolve, BackgroundTimeLimit};

/// 沙箱外執行對模型的可用性（只影響工具定義與說明，不影響權限判定）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SandboxStatus {
    /// 沙箱未啟用或 bwrap 不可用：參數與現在完全相同。
    #[default]
    Unavailable,
    /// 沙箱啟用且允許要求在沙箱外執行：參數有 `dangerouslyDisableSandbox`。
    Available,
    /// 沙箱啟用但停用沙箱外執行：參數存在，說明已停用。
    Disabled,
}

/// 從設定判斷沙箱外執行對模型的可用性。
pub fn sandbox_status(settings: &oh_my_moda_config::settings::Settings) -> SandboxStatus {
    if !settings.sandbox.enabled {
        return SandboxStatus::Unavailable;
    }
    if sandbox::availability::get().bwrap().is_none() {
        return SandboxStatus::Unavailable;
    }
    if settings.sandbox.allow_unsandboxed_commands {
        return SandboxStatus::Available;
    }
    SandboxStatus::Disabled
}

/// 執行 Bash 命令的工具；給模型的說明見 `about`。
#[derive(Clone)]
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
    /// SA-191：背景輸出上限（預設 1 GiB）。不從模型參數讀，避免模型自行調高繞過上限。
    output_limit: u64,
    /// SA-354：沙箱外執行對模型的可用性，決定工具定義是否提供 `dangerouslyDisableSandbox`。
    sandbox_status: SandboxStatus,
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
            oh_my_moda_config::terminal_output::print(|| eprintln!("warning: invalid OMMD_BASH_TIMEOUT_SECS=\"{shown}\"; falling back to 30s"));
            DEFAULT_BASH_TIMEOUT_SECS
        }
    }
}

impl BashTool {
    pub fn new() -> Self {
        Self { session_id: None, bare: false, tasks_dir: None, unattended: false, text_prompt: false, output_limit: tasks::OUTPUT_LIMIT_BYTES, sandbox_status: SandboxStatus::default() }
    }

    /// D-063：綁定目前會話；子程序環境帶 `OMMD_SESSION_ID=<session_id>`。
    pub fn with_session_id(session_id: impl Into<String>) -> Self {
        Self { session_id: Some(session_id.into()), bare: false, tasks_dir: None, unattended: false, text_prompt: false, output_limit: tasks::OUTPUT_LIMIT_BYTES, sandbox_status: SandboxStatus::default() }
    }

    /// FR-021-07／AC-021-10：標記為裸模式，拒絕 `run_in_background`。
    pub fn with_bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// 只在前景執行的複本：逾時就停止，不移入背景（SA-331）。
    pub(crate) fn foreground_only(&self) -> Self {
        self.clone().with_bare()
    }

    /// SA-354：設定沙箱外執行對模型的可用性（比照 `with_bare`）。
    pub fn with_sandbox_status(mut self, status: SandboxStatus) -> Self {
        self.sandbox_status = status;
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

    /// SA-191：設定背景輸出上限（預設 1 GiB）。不從模型參數讀，避免模型自行調高繞過上限；供測試用。
    #[doc(hidden)]
    pub fn with_output_limit(mut self, bytes: u64) -> Self {
        self.output_limit = bytes;
        self
    }

    /// 供 `bind_session` 綁定新會話時保留既有設定（lead 督導 12）。
    pub(crate) fn bare(&self) -> bool {
        self.bare
    }
    /// 供 `bind_session` 綁定新會話時保留既有設定（lead 督導 12）。
    pub(crate) fn unattended(&self) -> bool {
        self.unattended
    }
    /// 供 `bind_session` 綁定新會話時保留既有設定（lead 督導 12）。
    pub(crate) fn text_prompt(&self) -> bool {
        self.text_prompt
    }

    /// SA-191：背景執行命令（委派至 tool/bash/spawn_background.rs）。
    pub(crate) async fn spawn_background(&self, command: String, args: Value) -> anyhow::Result<Value> {
        let timeout_ms = args.get("timeout").and_then(|v| v.as_u64());
        let limit = time_limit::resolve(self.unattended, self.text_prompt, timeout_ms);
        let description = args.get("description").and_then(|v| v.as_str()).map(|s| s.to_string());

        let task_id = tasks::make_task_id();
        let starter = tasks::current_starter();
        let session_id = self.session_id.as_deref();
        let unsandboxed = sandbox::unsandboxed::requested("bash", &args);

        spawn_background(
            command,
            unsandboxed,
            self.tasks_dir.clone(),
            task_id,
            limit,
            starter,
            session_id,
            description,
            self.output_limit,
        )
        .await
    }
}

#[async_trait]
impl Tool for BashTool {
    fn name(&self) -> String {
        "bash".to_string()
    }

    fn description(&self) -> String {
        let base = about::description(shell::current().kind(), self.bare, migrate::background_disabled());
        match self.sandbox_status {
            SandboxStatus::Unavailable => base,
            SandboxStatus::Available => format!("{} {}", base, about::unsandboxed_available()),
            SandboxStatus::Disabled => format!("{} {}", base, about::unsandboxed_disabled()),
        }
    }

    fn input_schema(&self) -> Value {
        let mut properties = json!({
            "command": {
                "type": "string",
                "description": about::command(shell::current().kind())
            }
        });
        // SA-354：沙箱啟用時提供 `dangerouslyDisableSandbox` 參數（Available 與 Disabled 皆提供，說明不同）。
        if matches!(self.sandbox_status, SandboxStatus::Available | SandboxStatus::Disabled) {
            properties.as_object_mut().unwrap().insert(
                "dangerouslyDisableSandbox".to_string(),
                json!({
                    "type": "boolean",
                    "description": about::dangerously_disable_sandbox(self.sandbox_status),
                }),
            );
        }
        // FR-021-07／AC-021-10：裸模式不提供這兩個參數（lead 督導 14）。
        // 裁決 9：CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1 時不提供 run_in_background（與 timeout 一併隱藏，timeout 只對背景有效）。
        if !self.bare && !migrate::background_disabled() {
            properties.as_object_mut().unwrap().insert(
                "run_in_background".to_string(),
                json!({
                    "type": "boolean",
                    "description": "When true, run the command in the background and return immediately with a `task_id` and `output_file`. You are notified when it finishes, so do not poll the output file or sleep to wait for it."
                }),
            );
            properties.as_object_mut().unwrap().insert(
                "timeout".to_string(),
                json!({
                    "type": "number",
                    "description": "Background timeout in milliseconds (maximum 2 hours). Only applies when `run_in_background` is true. Foreground timeout is unchanged (OMMD_BASH_TIMEOUT_SECS)."
                }),
            );
        }
        json!({
            "type": "object",
            "properties": properties,
            "required": ["command"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        // FR-021-10／AC-021-10：裸模式下 Bash 不接受 run_in_background。
        // `timeout` 在裸模式下不拒絕，維持原行為（lead 督導 14）。
        if self.bare && args.get("run_in_background").is_some() {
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
        // 裁決 9：停用背景時忽略模型傳入的 run_in_background，照前景執行。
        if !migrate::background_disabled() && args.get("run_in_background").and_then(|v| v.as_bool()).unwrap_or(false) {
            return self.spawn_background(command, args).await;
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
        let unsandboxed = sandbox::unsandboxed::requested("bash", &args);
        let (mut cmd, sandbox) = sandbox::shell_command(&command, unsandboxed)?;
        if let Some(dir) = &cwd {
            cmd.current_dir(dir);
        }
        // 金鑰與會改變 shell 行為的變數已由 `config::shell` 移除（D-116、FR-320-04）。
        let mut cmd = tokio::process::Command::from(cmd);
        // SA-333：唯讀的 git 不搶索引鎖（FR-304-13）
        git_locks::set(&mut cmd);
        oh_my_moda_config::env::subprocess::mark_agent_child(cmd.as_std_mut()); // SA-444
        // REQ-197-06(b)：子程序 env 注入 OMMD_SCRATCHPAD_DIR。
        if let Ok(dir) = std::env::var("OMMD_SCRATCHPAD_DIR") {
            cmd.env("OMMD_SCRATCHPAD_DIR", dir);
        }
        // D-063：子程序 env 匯出目前會話 id（不改本行程環境）。
        if let Some(id) = &self.session_id {
            cmd.env(SESSION_ID_ENV, id);
        }
        let limit = Duration::from_secs(bash_timeout_secs());
        let outcome = proc_group::run_foreground(cmd, limit, capture::Limits::default(), make_task_id(), self.output_limit).await?;
        match outcome {
            proc_group::Foreground::Done(output) => {
                background::note(output.group, cwd, &command);
                let note = sandbox.and_then(|s| s.finish(&output));
                let mut result = output.into_result(&command)?;
                if let Some(note) = note {
                    result["note"] = json!(note);
                }
                Ok(result)
            }
            // SA-191 第 2 段：逾時移入背景（裁決 1～6）；不移入的情況照舊停止（裁決 2）。
            proc_group::Foreground::Pending(pending) => {
                if migrate::blocked(&command, self.bare) {
                    return Err(pending.give_up(limit).await);
                }
                let cwd = cwd.unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
                migrate::migrate(
                    pending,
                    sandbox,
                    migrate::Migrate {
                        command: &command,
                        description: args.get("description").and_then(|v| v.as_str()).map(str::to_string),
                        tasks_dir: self.tasks_dir.clone(),
                        limit: resolve(self.unattended, self.text_prompt, None),
                        output_limit: self.output_limit,
                        timeout: limit,
                        cwd,
                        starter: tasks::current_starter(),
                    },
                )
                .await
            }
        }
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
