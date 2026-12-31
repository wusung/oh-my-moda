//! REQ-051 FR-051-01、02（SA-334）：本行程是否為 safe mode。
//!
//! 命令列旗標在啟動時已寫成環境變數（cli `setup/settings_env.rs`），所以各自訂功能的載入點
//! 不必逐層傳遞旗標；子程序也會繼承。設定檔中停用的鍵見 `settings/safe_mode.rs`。

pub const ENV: &str = "CLAUDE_CODE_SAFE_MODE";

/// safe mode 啟用中：不載入指示檔、自訂輸出樣式，也不自動記錄記憶。
pub fn active() -> bool {
    enabled(std::env::var(ENV).ok().as_deref())
}

/// `1`、`true`、`yes`、`on`（不分大小寫）啟用；其他值不啟用。
fn enabled(value: Option<&str>) -> bool {
    value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
}

#[cfg(test)]
mod tests;
