//! 專案指示檔的載入（REQ-008、REQ-015、REQ-021、REQ-312）：Agent 建構、`--bare`、壓縮後重新載入與 `/context` 共用。

use super::system_prompt_parts::{write_claude_md, ClaudeMdCell};
use crate::claude_md::{load_add_dirs, load_managed, load_restricted, load_with_imports, ClaudeMdInjection, LoadedFile};
use crate::subagent::startup::Instructions;
use oh_my_moda_config::settings::Settings;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

/// 已印過的警告。每建立一個 Agent（含子代理）都會載入一次，同一則只印一次。
static SHOWN: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Mutex::default);

/// 依 `cell` 的範圍載入本次 session 的指示檔與規則並存入 `cell`；警告印到 stderr。
pub(crate) fn load_into(cell: &ClaudeMdCell, bare: bool, settings: &Settings) {
    let loaded = load_scoped(cell.scope(), bare, settings);
    for warning in loaded.warnings {
        if SHOWN.lock().unwrap_or_else(|e| e.into_inner()).insert(warning.clone()) {
            oh_my_moda_config::terminal_output::print(|| eprintln!("{warning}"));
        }
    }
    write_claude_md(cell, loaded.block);
    cell.set_scoped(loaded.scoped);
    cell.set_memory(loaded.memory);
}

/// 縮小子代理的指示檔範圍並重新載入（REQ-332 FR-332-16）。範圍留在 `cell`，壓縮後重新載入時沿用。
pub(crate) fn restrict(cell: &ClaudeMdCell, scope: Instructions, bare: bool, settings: &Settings) {
    if scope == Instructions::All {
        return; // 建立 Agent 時已全部載入
    }
    cell.set_scope(scope);
    load_into(cell, bare, settings);
}

/// 載入主會話的指示檔，不印警告。
pub(crate) fn load_session(bare: bool, settings: &Settings) -> ClaudeMdInjection {
    load_scoped(Instructions::All, bare, settings)
}

/// 載入 `scope` 範圍的指示檔，不印警告。
/// - `bare`：只讀 `--add-dir` 指定目錄的指示檔，不做自動探索（FR-021-04）。
/// - 否則：自動探索的專案／使用者層；測試 HOME（`ommd-agent-test-home`）不載入。
fn load_scoped(scope: Instructions, bare: bool, settings: &Settings) -> ClaudeMdInjection {
    if scope == Instructions::None || (bare && scope == Instructions::ManagedOnly) {
        return ClaudeMdInjection::default();
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let home = dirs::home_dir().unwrap_or_else(|| cwd.clone());
    if oh_my_moda_config::restricted::active() {
        return load_restricted(scope != Instructions::ManagedOnly, &cwd, &home, settings);
    }
    if bare {
        return load_add_dirs(oh_my_moda_config::add_dir::cli_dirs(), &cwd, &home, settings);
    }
    if std::env::var("HOME").is_ok_and(|home| home.contains("ommd-agent-test-home")) {
        return ClaudeMdInjection::default();
    }
    if scope == Instructions::ManagedOnly {
        let mut out = ClaudeMdInjection::default();
        load_managed(&mut out);
        return out;
    }
    let mut out = load_with_imports(&cwd, &home, settings);
    // SA-178：主會話開始時帶入 MEMORY.md（bare / ManagedOnly / None / 測試 HOME 已在上面提早回傳）。
    if let Some(memory) = crate::auto_memory::load(&cwd, Some(&home), &mut out.warnings) {
        out.files.push(LoadedFile::new("auto-memory", &memory.path, &memory.text));
        out.memory = Some(memory.text);
    }
    out
}
