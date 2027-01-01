//! D-116：啟動第三方子程序前，移除不該繼承的環境變數。

use super::{supplier, SENSITIVE_ENV_VARS};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::process::Command;

/// `supplier` 為供應商列出的變數（FR-323-18）。
fn remove_keys(cmd: &mut Command, supplier: &BTreeSet<String>) {
    for var in SENSITIVE_ENV_VARS.iter().copied().chain(supplier.iter().map(String::as_str)) {
        cmd.env_remove(var);
    }
}

/// 移除 `cmd` 會繼承的使用者金鑰（[`SENSITIVE_ENV_VARS`] 與供應商的 `env` 變數），其他變數不變。
///
/// 用於執行第三方命令的子程序：Bash、hook、`statusLine`、stdio MCP 與其健康檢查、
/// 外掛安裝命令。ommd 自己的子行程（背景工作的 daemon、respawn、attach）需要金鑰，不可呼叫。
///
/// 必須在套用設定明確給的環境變數**之前**呼叫，否則會連明確給的值一起移除。
/// tokio 的 `Command` 以 `as_std_mut()` 傳入。
///
/// 設定檔 `env` 的 `HOME` 不寫入 ommd 自己的環境，也在這裡交給子程序（D-145）。
pub fn remove_inherited_credentials(cmd: &mut Command) {
    remove_keys(cmd, &supplier::names());
    if let Some(home) = crate::settings_env::settings_home() {
        cmd.env("HOME", home);
    }
}

/// D-280：建立第三方子程序命令，建立後**立即**移除 `SENSITIVE_ENV_VARS`。
/// 所有啟動外部程式的地方皆改用此函式（或 [`sensitive_tokio_command`]），
/// 避免金鑰環境變數洩漏給 `git`、`gh`、`tmux`、IDE、剪貼簿等子程序。
/// 設定檔 `env` 的 `HOME` 同樣交給子程序（D-145）。
/// 必須在套用設定明確給的環境變數**之前**建立，否則會連明確給的值一起移除。
pub fn sensitive_command(program: impl AsRef<OsStr>) -> Command {
    let mut cmd = Command::new(program);
    remove_inherited_credentials(&mut cmd);
    cmd
}

/// [`sensitive_command`] 的 tokio 版本。
pub fn sensitive_tokio_command(program: impl AsRef<OsStr>) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(program);
    remove_inherited_credentials(cmd.as_std_mut());
    cmd
}

/// SA-444（REQ-412 FR-412-01）：標記子行程是由代理啟動的。固定為 `1`，在設定的 `env` 之後呼叫
/// （例外：stdio MCP 在伺服器自己的 `env` 之前呼叫）。
pub fn mark_claude_code(cmd: &mut Command) {
    cmd.env("CLAUDECODE", "1");
}

/// [`mark_claude_code`] 再加 `CLAUDE_CODE_CHILD_SESSION`：代理執行的命令（Bash、hook、`statusLine`）用。
pub fn mark_agent_child(cmd: &mut Command) {
    mark_claude_code(cmd);
    cmd.env("CLAUDE_CODE_CHILD_SESSION", "1");
}

/// D-280 Scope 2：再啟動 ommd 自己的子行程（daemon/respawn/attach），**不**移除金鑰。
/// 背景工作階段、respawn、attach 需繼承 API 金鑰才能完成模型請求，
/// 故刻意不使用 [`sensitive_command`]。
pub fn ommd_self_command(program: impl AsRef<OsStr>) -> Command {
    Command::new(program)
}

#[cfg(test)]
mod tests;
