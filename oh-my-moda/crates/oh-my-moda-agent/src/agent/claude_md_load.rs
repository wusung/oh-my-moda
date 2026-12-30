//! 專案指示檔的載入（REQ-008、REQ-015、REQ-021、REQ-312）：Agent 建構、`--bare`、壓縮後重新載入與 `/context` 共用。

use super::system_prompt_parts::{write_claude_md, ClaudeMdCell};
use crate::claude_md::{load_add_dirs, load_with_imports, ClaudeMdInjection};
use oh_my_moda_config::settings::Settings;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

/// 已印過的警告。每建立一個 Agent（含子代理）都會載入一次，同一則只印一次。
static SHOWN: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);

/// 載入本次 session 的指示檔與規則並存入 `cell`；警告印到 stderr。
pub(crate) fn load_into(cell: &ClaudeMdCell, bare: bool, settings: &Settings) {
    let loaded = load_session(bare, settings);
    for warning in loaded.warnings {
        if SHOWN.lock().unwrap_or_else(|e| e.into_inner()).insert(warning.clone()) {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{warning}"));
        }
    }
    write_claude_md(cell, loaded.block);
    cell.set_scoped(loaded.scoped);
}

/// 載入本次 session 的指示檔，不印警告。
/// - `bare`：只讀 `--add-dir` 指定目錄的指示檔，不做自動探索（FR-021-04）。
/// - 否則：自動探索的專案／使用者層；測試 HOME（`ommd-agent-test-home`）不載入。
pub(crate) fn load_session(bare: bool, settings: &Settings) -> ClaudeMdInjection {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let home = dirs::home_dir().unwrap_or_else(|| cwd.clone());
    if bare {
        return load_add_dirs(oh_my_moda_config::add_dir::cli_dirs(), &cwd, &home, settings);
    }
    if std::env::var("HOME").is_ok_and(|home| home.contains("ommd-agent-test-home")) {
        return ClaudeMdInjection::default();
    }
    load_with_imports(&cwd, &home, settings)
}
