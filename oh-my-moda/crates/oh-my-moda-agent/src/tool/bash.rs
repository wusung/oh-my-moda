use crate::tool::{sandbox, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use oh_my_moda_config::shell::{self, bashrc_snapshot};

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

/// Default foreground timeout in milliseconds, per FR-250-04-01.
const DEFAULT_BASH_TIMEOUT_MS: u64 = 120_000;
/// Foreground timeout ceiling in milliseconds, per FR-250-04-01.
const MAX_BASH_TIMEOUT_MS: u64 = 600_000;

/// Parse a positive u64 from an optional environment value.
fn env_u64(raw: &Option<String>) -> Option<u64> {
    raw.as_deref().and_then(|s| s.trim().parse::<u64>().ok()).filter(|&n| n > 0)
}

/// 將命令放進單引號字串，供 `eval '...'` 由內層 bash 重新解析；外層不做任何展開。
/// 單引號本身以 `'\''` 逃逸。
fn single_quoted(command: &str) -> String {
    let mut out = String::with_capacity(command.len() + 2);
    out.push('\'');
    for c in command.chars() {
        if c == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

/// FR-320-11：非 bare 模式下，第一次執行前載入 ~/.bashrc 快照，之後的命令以 `source` 快照後
/// 再以 `eval` 重新解析。`source` 重現別名與函式、`shopt -s expand_aliases` 開啟別名展開，
/// `eval` 讓別名在解析時就被展開（非互動 bash 預設關閉別名展開，且展開發生於解析階段）。
/// `source` 失敗（快照不存在、語法錯誤、extglob 函式等）不得阻止命令執行，改為直接執行
/// 原始 command。extglob/failglob 在 source 時可由 .bashrc 開啟，但在 `eval` 使用者命令前
/// 強制關閉，避免啟動檔的選項影響後續判定與執行。
/// bare 模式與快照失敗時皆直接用原始 command。
/// 權限判定（上游）仍讀原始 `command`，這裡只改讓 shell 套用別名與函式。
fn exec_command(command: &str, bare: bool) -> String {
    if bare {
        return command.to_string();
    }
    match bashrc_snapshot(shell::current()) {
        Some(snapshot) => match snapshot.path() {
            Some(path) => format!(
                "source '{}' || true; shopt -s expand_aliases; shopt -u extglob failglob; eval {}",
                path.display(),
                single_quoted(command)
            ),
            None => command.to_string(),
        },
        None => command.to_string(),
    }
}

/// Resolve the foreground bash command timeout in milliseconds.
///
/// Precedence: per-call `timeout` argument (ms) > `OMMD_BASH_TIMEOUT_SECS`
/// (legacy, seconds × 1000) > default 120000 ms. `BASH_DEFAULT_TIMEOUT_MS`
/// may raise the default (only upward); `BASH_MAX_TIMEOUT_MS` may raise the
/// ceiling. Values above the ceiling are clamped, never erroring.
fn bash_timeout_ms(timeout_ms: Option<u64>) -> u64 {
    let mut default_ms = DEFAULT_BASH_TIMEOUT_MS;
    let mut max_ms = MAX_BASH_TIMEOUT_MS;

    // BASH_DEFAULT_TIMEOUT_MS：只能調高，無法解析時忽略。
    if let Some(v) = env_u64(&std::env::var("BASH_DEFAULT_TIMEOUT_MS").ok()) {
        default_ms = v.max(default_ms);
        if v > max_ms {
            max_ms = v;
        }
    }

    // BASH_MAX_TIMEOUT_MS：調高上限；無法解析時忽略。
    if let Some(v) = env_u64(&std::env::var("BASH_MAX_TIMEOUT_MS").ok()) {
        if v > max_ms {
            max_ms = v;
        }
    }

    // OMMD_BASH_TIMEOUT_SECS（秒）保留且優先於預設。
    let env_ms = oh_my_moda_config::env::lookup_env("OMMD_BASH_TIMEOUT_SECS")
        .and_then(|raw| raw.parse::<u64>().ok().filter(|&s| s >= 1))
        .map(|s| s * 1000);

    let base = env_ms.unwrap_or(default_ms);
    // Per-call `timeout`（毫秒）優先於環境變數；0 視為未給。
    let requested = timeout_ms.filter(|&t| t > 0);
    requested.unwrap_or(base).min(max_ms)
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
        // 裁決 9：CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1 時不提供 run_in_background。
        // `timeout`（毫秒）同時適用於前景與背景；前景未給時以 `OMMD_BASH_TIMEOUT_SECS`（秒）決定，預設 120000 ms、上限 600000 ms。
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
                    "description": "Timeout in milliseconds. Foreground default is 120000 ms with a 600000 ms ceiling; `OMMD_BASH_TIMEOUT_SECS` (seconds) applies when `timeout` is not given. Also the background execution upper limit when `run_in_background` is true."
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
        // FR-250-04-01：前景時限預設 120000 ms、上限 600000 ms；`timeout`
        // 參數（毫秒）與 `OMMD_BASH_TIMEOUT_SECS`（秒）可覆蓋。
        // REQ-073：沙箱啟用時改在 bwrap 內執行；`sandbox` 須活到命令結束。
        // D-284：命令在呼叫者執行單元的目錄執行，不依賴行程目錄。
        let exec_command = exec_command(&command, self.bare);
        let cwd = crate::exec_cwd::current().ok();
        let unsandboxed = sandbox::unsandboxed::requested("bash", &args);
        let (mut cmd, sandbox) = sandbox::shell_command(&exec_command, unsandboxed)?;
        if let Some(dir) = &cwd {
            cmd.current_dir(dir);
        }
        // 金鑰與會改變 shell 行為的變數已由 `config::shell` 移除（D-116、FR-320-04）。
        let mut cmd = tokio::process::Command::from(cmd);
        // SA-333：唯讀的 git 不搶索引鎖（FR-304-13）
        git_locks::set(&mut cmd);
        // REQ-197-06(b)：子程序 env 注入 OMMD_SCRATCHPAD_DIR。
        if let Ok(dir) = std::env::var("OMMD_SCRATCHPAD_DIR") {
            cmd.env("OMMD_SCRATCHPAD_DIR", dir);
        }
        // D-063：子程序 env 匯出目前會話 id（不改本行程環境）。
        if let Some(id) = &self.session_id {
            cmd.env(SESSION_ID_ENV, id);
        }
        let timeout_ms = args.get("timeout").and_then(|v| v.as_u64());
        // FR-250-04-01：前景時限以毫秒為單位，預設 120000 ms、上限 600000 ms；
        // `timeout` 參數優先，未給時以 `OMMD_BASH_TIMEOUT_SECS`（秒）決定。
        let limit = Duration::from_millis(bash_timeout_ms(timeout_ms));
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
mod tests;
