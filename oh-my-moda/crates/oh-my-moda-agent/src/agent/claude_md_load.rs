//! 專案指示檔的載入（REQ-008、REQ-015、REQ-021）：Agent 建構、`--bare`、壓縮後重新載入共用。

use std::path::PathBuf;

/// 本次 session 應注入的指示檔區塊。
/// - `bare`：只讀 `--add-dir` 指定目錄的指示檔，不做自動探索（FR-021-04）。
/// - 否則：自動探索的專案／使用者層；測試 HOME（`ommd-agent-test-home`）不載入。
pub(crate) fn load_session_block(bare: bool) -> Option<String> {
    if bare {
        let extra = crate::claude_md::load_add_dirs(oh_my_moda_config::add_dir::cli_dirs());
        extra.warnings.iter().for_each(|w| oh_my_moda_config::terminal_output::print(|| eprintln!("{w}")));
        return extra.block;
    }
    if std::env::var("HOME").is_ok_and(|home| home.contains("ommd-agent-test-home")) {
        return None;
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let home = dirs::home_dir().unwrap_or_else(|| cwd.clone());
    let injection = crate::claude_md::load_injection(&cwd, &home);
    injection.warnings.iter().for_each(|w| oh_my_moda_config::terminal_output::print(|| eprintln!("{w}")));
    injection.block
}
