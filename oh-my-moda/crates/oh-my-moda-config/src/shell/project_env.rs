//! 設定檔 `env` 中與 shell 有關的變數（FR-320-05）。
//!
//! 專案檔不得決定用哪個 shell、載入哪些檔案或函式：`BASH_FUNC_ls%%` 可以讓已允許的 `ls`
//! 執行任意內容。REQ-297 FR-297-09 的完整清單尚未實作（SA-320），完成時併入 [`is_blocked`]。

use super::search::NAMES;
use super::REMOVED;
use crate::managed_path::resolve_managed_settings;
use crate::settings::candidate_settings_paths;
use crate::settings::layer_merge::read_obj;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// 專案層與 local 層不得設定的變數。
pub(super) fn is_blocked(name: &str) -> bool {
    REMOVED.contains(&name) || NAMES.contains(&name) || name.starts_with("BASH_FUNC_")
}

fn env_block(path: &Path) -> Option<Map<String, Value>> {
    // 檔案錯誤已由設定載入流程回報
    match read_obj(path).ok()?.remove("env")? {
        Value::Object(env) => Some(env),
        _ => None,
    }
}

/// managed、custom 與使用者層指定的 shell，優先於啟動環境（REQ-297 OQ-1）。
pub(super) fn trusted_shell() -> Option<(&'static str, PathBuf)> {
    let layers = resolve_managed_settings().into_iter().chain(candidate_settings_paths());
    let trusted = layers.filter(|(layer, _)| matches!(layer.as_str(), "managed" | "custom" | "user"));
    trusted.filter_map(|(_, path)| env_block(&path)).find_map(|env| shell_in(&env))
}

fn shell_in(env: &Map<String, Value>) -> Option<(&'static str, PathBuf)> {
    NAMES.into_iter().find_map(|name| Some((name, env.get(name)?.as_str().filter(|v| !v.is_empty())?.into())))
}

/// 在 debug log 寫出專案檔中不採用的變數名稱，不含值。
pub(super) fn report() {
    if !crate::debug::enabled_for("shell") {
        return;
    }
    for (layer, path) in candidate_settings_paths() {
        if !matches!(layer.as_str(), "project" | "local") {
            continue;
        }
        for name in env_block(&path).iter().flat_map(Map::keys).filter(|n| is_blocked(n)) {
            crate::debug::log("shell", format!("ignoring env {name:?} in {}: project settings cannot set it", path.display()));
        }
    }
}
