//! D-116：啟動第三方子程序前，移除不該繼承的環境變數。
//!
//! D-368（REQ-303 FR-303-D368-1／2）：自訂標頭 `OMMD_CUSTOM_HEADERS`／
//! `ANTHROPIC_CUSTOM_HEADERS` 在 Bash、hook、stdio MCP 伺服器中照 CC 保留（不移除），
//! 但 ommd 內部呼叫的 `git`／`gh` 不帶它們，避免 repo 的 git hook 或第三方工具讀到
//! 可能含 `Authorization` 的標頭。金鑰類變數由 `SENSITIVE_ENV_VARS` 移除，與自訂標頭
//! 分開套用，兩者可互不干擾。

use super::{supplier, SENSITIVE_ENV_VARS};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::process::Command;

/// `OMMD_CUSTOM_HEADERS`／`ANTHROPIC_CUSTOM_HEADERS`：內部 git／gh 不帶，
/// Bash、hook、stdio MCP 保留（REQ-303 FR-303-D368-1／2）。
pub const CUSTOM_HEADER_ENV_VARS: &[&str] = &[
    "OMMD_CUSTOM_HEADERS",
    "ANTHROPIC_CUSTOM_HEADERS",
];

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

/// D-368：同 [`remove_inherited_credentials`]，並再移除自訂標頭變數
/// [`CUSTOM_HEADER_ENV_VARS`]。供 ommd 內部呼叫的 `git`／`gh` 使用。
/// Bash、hook、stdio MCP 不用此函式，因為它們須保留自訂標頭（照 CC）。
pub fn remove_inherited_credentials_and_custom_headers(cmd: &mut Command) {
    remove_inherited_credentials(cmd);
    for var in CUSTOM_HEADER_ENV_VARS {
        cmd.env_remove(var);
    }
}

/// D-368：只移除自訂標頭變數 [`CUSTOM_HEADER_ENV_VARS`]，不動金鑰。
/// 供已經走過 [`sensitive_command`]（已移除金鑰）的內部 `gh`／`glab` 使用，
/// 補上自訂標頭的移除。
pub fn remove_custom_headers(cmd: &mut Command) {
    for var in CUSTOM_HEADER_ENV_VARS {
        cmd.env_remove(var);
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

/// D-368：建立 ommd 內部呼叫的 `git` 命令。除 `SENSITIVE_ENV_VARS`（API 金鑰等）外，
/// 也移除自訂標頭變數，避免 repo 的 git hook 或 `git` 自身讀到 `Authorization` 等內容。
/// Bash、hook、stdio MCP 照 CC 保留自訂標頭，故不走此函式。
pub fn internal_git_command() -> Command {
    let mut cmd = Command::new("git");
    remove_inherited_credentials_and_custom_headers(&mut cmd);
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
