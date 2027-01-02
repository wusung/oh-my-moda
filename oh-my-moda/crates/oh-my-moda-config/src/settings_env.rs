//! D-145（REQ-297 階段 A）：設定檔的 `env` 區段。合併與套用只在這裡實作。
//!
//! [`apply`] 在啟動時把合併結果寫入行程環境，ommd 本身與子程序因此看到相同的值。套用後分不出值來自
//! shell 還是設定檔，所以另外保留啟動環境（[`launch_var`]）與每個變數的來源檔（[`source`]）。
//!
//! `HOME` 例外：ommd 以它尋找設定檔、信任清單與憑證，套用後改變會換成另一組，因此只交給子程序
//! （[`command_home`]）。

mod blocked;
mod merge;

use crate::settings::{candidate_paths, candidate_settings_paths, is_user_claude_settings, resolve_managed_settings};
use merge::{Entry, Merged};
use serde_json::Value;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const HOME: &str = "HOME";

struct State {
    launch: HashMap<OsString, OsString>,
    merged: Merged,
}

/// 沒有套用過（單元測試、其他使用 library 的程式）時，下列函式都只看行程環境。
static STATE: OnceLock<State> = OnceLock::new();

/// 合併並套用設定檔的 `env`；回傳要顯示給使用者的警告。只有第一次呼叫有作用。
///
/// 要讀哪些設定檔（`OMMD_SETTINGS_FILE`、`OMMD_SETTING_SOURCES`）必須先決定；由旗標寫入環境的值
/// 要在這之後才寫入，才不會被蓋掉。
///
/// # Safety
/// 會改動行程環境，須在其他執行緒建立前呼叫。
pub unsafe fn apply() -> &'static [String] {
    let state = STATE.get_or_init(|| State {
        launch: std::env::vars_os().collect(),
        merged: Merged::from_files(resolve_managed_settings().into_iter().chain(candidate_settings_paths())),
    });
    for (name, entry) in state.merged.entries.iter().filter(|(name, _)| *name != HOME) {
        // SAFETY: 由呼叫端保證此時只有單一執行緒。
        unsafe { std::env::set_var(name, &entry.value) };
    }
    &state.merged.warnings
}

/// 把套用結果寫入除錯記錄，只寫名稱與檔案。偵錯模式可由 `env` 啟用，所以要在套用之後另外呼叫。
pub fn log_applied() {
    let Some(state) = STATE.get() else { return };
    for (name, entry) in &state.merged.entries {
        crate::debug::log_with("settings", || format!("applied {} from the env section of {}", name.escape_debug(), entry.file.display()));
    }
    for line in &state.merged.blocked {
        crate::debug::log("settings", line);
    }
}

fn entry(name: &str) -> Option<&'static Entry> {
    STATE.get()?.merged.entries.get(name)
}

/// 提供 `name` 的設定檔；`None`＝來自啟動環境，或沒有設定。
pub fn source(name: &str) -> Option<&'static Path> {
    entry(name).map(|e| e.file.as_path())
}

/// 啟動時的值，不受設定檔影響（FR-297-11）。
pub fn launch_var(name: &str) -> Option<String> {
    match STATE.get() {
        Some(state) => state.launch.get(&OsString::from(name))?.clone().into_string().ok(),
        None => std::env::var(name).ok(),
    }
}

/// D-358（FR-021-01）：啟動環境或使用者層、`--settings`、managed 的 `env` 是否要求裸模式。
/// 專案與 local 層的值套用時已濾掉，不會成為 [`source`]。
pub fn bare_requested() -> bool {
    ["OMMD_SIMPLE", "CLAUDE_CODE_SIMPLE"].iter().any(|name| {
        launch_var(name).as_deref() == Some("1") || (source(name).is_some() && std::env::var(name).as_deref() == Ok("1"))
    })
}

/// 子程序會看到的值：設定檔優先，其次是啟動環境。
pub fn effective_var(name: &str) -> Option<String> {
    entry(name).map(|e| e.value.clone()).or_else(|| std::env::var(name).ok())
}

/// 子程序的 `HOME`；命令中的 `~` 與 `$HOME` 以它展開。
pub fn command_home() -> Option<PathBuf> {
    settings_home().map(PathBuf::from).or_else(|| std::env::var_os(HOME).map(PathBuf::from))
}

/// 設定檔指定、與 ommd 自己不同的 `HOME`。
pub(crate) fn settings_home() -> Option<&'static str> {
    entry(HOME).map(|e| e.value.as_str())
}

/// 用於 ommd 啟動的另一個 ommd：還原成啟動環境，由它自己重新套用。否則設定檔已刪除的變數會留下，
/// 套用過的值也會被當成啟動環境。須在設定其他環境變數之前呼叫。
pub fn restore_launch_env(cmd: &mut Command) {
    let Some(state) = STATE.get() else { return };
    for name in state.merged.entries.keys().filter(|name| *name != HOME) {
        match state.launch.get(&OsString::from(name)) {
            Some(value) => cmd.env(name, value),
            None => cmd.env_remove(name),
        };
    }
}

/// ommd 自己讀取的變數：新名優先，其次是舊名；空字串視為未設定。
/// 值來自舊名或 `~/.claude/settings.json` 時各提示一次。
pub(crate) fn lookup(key: &str) -> Option<String> {
    let legacy = crate::env::legacy_names(key).iter().copied();
    let name = std::iter::once(key).chain(legacy).find(|name| non_empty(name).is_some())?;
    if name != key {
        crate::env::warn_legacy_env_once();
    }
    warn_if_claude_settings(name);
    non_empty(name)
}

/// 只查 `name`，不改用舊名，也不印提示；空字串視為未設定。
pub(crate) fn non_empty(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// 實際採用 `name` 之後呼叫：值來自舊名或 `~/.claude/settings.json` 時各提示一次。
pub(crate) fn warn_if_fallback(name: &str) {
    if name.starts_with("ANTHROPIC_") {
        crate::env::warn_legacy_env_once();
    }
    warn_if_claude_settings(name);
}

fn warn_if_claude_settings(name: &str) {
    if source(name).is_some_and(is_user_claude_settings) {
        crate::env::warn_claude_settings_once();
    }
}

/// 另一個工作階段以自己的 `--settings`、`--setting-sources` 啟動時會看到的值。
pub struct Preview(Merged);

/// `--settings` 的值。
pub enum Custom<'a> {
    File(PathBuf),
    Json(&'a str),
}

impl Preview {
    /// 沒有指定的旗標沿用目前行程的設定，與它啟動的行程相同。
    pub fn new(custom: Option<Custom>, sources: Option<&str>) -> Self {
        let inherited = |name| crate::env::lookup_env(name);
        let sources = sources.map(str::to_string).or_else(|| inherited("OMMD_SETTING_SOURCES"));
        let mut merged = Merged::from_files(resolve_managed_settings());
        let file = match custom {
            Some(Custom::Json(json)) => {
                if let Ok(Value::Object(settings)) = serde_json::from_str(json) {
                    merged.add("custom", Path::new("--settings"), &settings);
                }
                None
            }
            Some(Custom::File(file)) => Some(file),
            None => inherited("OMMD_SETTINGS_FILE").map(PathBuf::from),
        };
        merged.add_files(candidate_paths(file, sources.as_deref()));
        Self(merged)
    }

    pub fn var(&self, name: &str) -> Option<OsString> {
        match self.0.entries.get(name) {
            Some(entry) => Some(entry.value.clone().into()),
            None => STATE.get().map_or_else(|| std::env::var_os(name), |s| s.launch.get(&OsString::from(name)).cloned()),
        }
    }

    pub fn source(&self, name: &str) -> Option<&Path> {
        self.0.entries.get(name).map(|e| e.file.as_path())
    }
}

#[cfg(test)]
mod tests;
