//! 專案指示檔的載入（REQ-008、REQ-015、REQ-021、REQ-312）：Agent 建構、`--bare`、壓縮後重新載入與 `/context` 共用。

use super::system_prompt_parts::{write_claude_md, ClaudeMdCell};
use crate::claude_md::{load_add_dirs, load_with_imports, ClaudeMdInjection};
use crate::subagent::startup::Instructions;
use oh_my_moda_config::settings::Settings;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

/// 已印過的警告。每建立一個 Agent（含子代理）都會載入一次，同一則只印一次。
static SHOWN: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);

/// 載入本次 session 的指示檔與規則並存入 `cell`；依 `scope` 決定指示檔範圍（REQ-332 FR-332-16）。
/// - `All`：照舊（全部層）。
/// - `ManagedOnly`：只有 managed 的 `claudeMd`。
/// - `None`：沒有。後兩者的 `scoped` 都是空的。`bare` 時 `ManagedOnly` 也是空的。
pub(crate) fn load_into(cell: &ClaudeMdCell, scope: Instructions, bare: bool, settings: &Settings) {
    let loaded = load_session_with_scope(bare, scope, settings);
    for warning in loaded.warnings {
        if SHOWN.lock().unwrap_or_else(|e| e.into_inner()).insert(warning.clone()) {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{warning}"));
        }
    }
    write_claude_md(cell, loaded.block);
    cell.set_scoped(loaded.scoped);
    cell.set_scope(scope);
}

/// 設定範圍後重新載入；`startup::apply` 與壓縮後的 `reload_claude_md` 呼叫。
/// 範圍存在共用儲存中（`cell`），壓縮後的 `reload_claude_md` 會自動沿用。
pub(crate) fn restrict(cell: &ClaudeMdCell, scope: Instructions, bare: bool, settings: &Settings) {
    load_into(cell, scope, bare, settings);
}

/// 載入本次 session 的指示檔，不印警告；依 `scope` 決定範圍。
/// - `bare`：只讀 `--add-dir` 指定目錄的指示檔，不做自動探索（FR-021-04）。
/// - 否則：自動探索的專案／使用者層；測試 HOME（`ommd-agent-test-home`）不載入。
pub(crate) fn load_session_with_scope(bare: bool, scope: Instructions, settings: &Settings) -> ClaudeMdInjection {
    if scope == Instructions::None {
        return ClaudeMdInjection::default();
    }
    if scope == Instructions::ManagedOnly && bare {
        return ClaudeMdInjection::default();
    }
    if scope == Instructions::ManagedOnly {
        let (block, file) = crate::claude_md::load_managed_claude_md();
        let mut out = ClaudeMdInjection::default();
        if let Some(b) = block {
            out.block = Some(b);
        }
        if let Some(f) = file {
            out.files.push(f);
        }
        return out;
    }
    // Instructions::All
    load_session(bare, settings)
}

/// 載入本次 session 的指示檔，不印警告（`All` 範圍，相容既有呼叫）。
pub(crate) fn load_session(bare: bool, settings: &Settings) -> ClaudeMdInjection {
    load_session_with_scope(bare, Instructions::All, settings)
}
