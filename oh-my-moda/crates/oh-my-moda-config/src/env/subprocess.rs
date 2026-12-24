//! D-116：啟動第三方子程序前，移除不該繼承的環境變數。

use super::SENSITIVE_ENV_VARS;
use std::process::Command;

/// 移除 `cmd` 會繼承的使用者金鑰（[`SENSITIVE_ENV_VARS`]），其他變數不變。
///
/// 用於執行第三方命令的子程序：Bash、hook、`statusLine`、stdio MCP 與其健康檢查、
/// 外掛安裝命令。ommd 自己的子行程（背景工作的 daemon、respawn、attach）需要金鑰，不可呼叫。
///
/// 必須在套用設定明確給的環境變數**之前**呼叫，否則會連明確給的值一起移除。
/// tokio 的 `Command` 以 `as_std_mut()` 傳入。
///
/// 設定檔 `env` 的 `HOME` 不寫入 ommd 自己的環境，也在這裡交給子程序（D-145）。
pub fn remove_inherited_credentials(cmd: &mut Command) {
    for var in SENSITIVE_ENV_VARS {
        cmd.env_remove(var);
    }
    if let Some(home) = crate::settings_env::settings_home() {
        cmd.env("HOME", home);
    }
}

#[cfg(test)]
mod tests;
