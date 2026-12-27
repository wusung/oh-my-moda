use crate::tool::{sandbox, Tool};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::any::Any;
use std::time::Duration;
use oh_my_moda_config::shell;

mod about;
mod background;
mod capture;
mod exit_meaning;
mod limits;
mod output;
mod proc_group;

pub(crate) use background::{running_in, Task};
pub(crate) use output::Finished;

/// 執行 Bash 命令的工具；給模型的說明見 `about`。
pub struct BashTool {
    /// D-063：目前會話 id；設定時以 `Command::env` 匯出 `OMMD_SESSION_ID` 給子程序。
    session_id: Option<String>,
    /// FR-021-07／AC-021-10：裸模式時 Bash 只接受 command／dangerouslyDisableSandbox／description／timeout，
    /// 傳 `run_in_background` 會回 InputValidationError。
    bare: bool,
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
        Self { session_id: None, bare: false }
    }

    /// D-063：綁定目前會話；子程序環境帶 `OMMD_SESSION_ID=<session_id>`。
    pub fn with_session_id(session_id: impl Into<String>) -> Self {
        Self { session_id: Some(session_id.into()), bare: false }
    }

    /// FR-021-07／AC-021-10：標記為裸模式，拒絕 `run_in_background`。
    pub fn with_bare(mut self) -> Self {
        self.bare = true;
        self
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
                }
            },
            "required": ["command"]
        })
    }

    async fn invoke(&self, args: Value) -> anyhow::Result<Value> {
        // FR-021-10／AC-021-10：裸模式下 Bash 不接受 run_in_background。
        if self.bare && args.get("run_in_background").is_some() {
            return Err(anyhow::anyhow!("An unexpected parameter `run_in_background` was provided"));
        }
        let command = args.get("command")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing or invalid 'command' for bash tool"))?;

        if command.trim().is_empty() {
            return Err(anyhow::anyhow!("Empty command"));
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
        let (mut cmd, sandbox) = sandbox::shell_command(command)?;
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
        background::note(output.group, cwd, command);
        let note = sandbox.and_then(|s| s.finish(&output));
        let mut result = output.into_result(command)?;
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
