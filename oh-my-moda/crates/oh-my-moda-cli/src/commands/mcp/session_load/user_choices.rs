//! D-137：專案 `.mcp.json` 伺服器的核准選擇存在使用者狀態檔 `~/.ommd.json` 的
//! `projects.<cwd>.enabledMcpjsonServers`／`disabledMcpjsonServers`，不放在專案內
//! （專案內的檔案可隨 repo 散布，不能當作使用者同意）。
//! 讀檔與原子寫入沿用 `config::local_store`，保留檔內其他所有鍵。

use super::local_choices::{remove_names, DISABLED, ENABLED};
use crate::commands::mcp::config::local_store::{object_entry, project_key, read_state, state_path, write_atomic};
use anyhow::Result;
use oh_my_moda_config::mcpjson_choices::{McpjsonChoices, SettingsVerdict};
use serde_json::{Map, Value};
use std::path::Path;

/// 提示訊息共用的核准方法。
pub(crate) const HOW_TO_APPROVE: &str =
    "核准方法：在互動模式啟動 ommd 回答，或在使用者設定 ~/.ommd/settings.json 的 enabledMcpjsonServers 列出";

/// 設定層加上 `cwd` 的使用者端紀錄。狀態檔無法讀取時視為沒有紀錄（讀取 local scope 時會回報）。
pub(crate) fn load(cwd: &Path) -> McpjsonChoices {
    let mut choices = McpjsonChoices::load();
    if let Ok(state) = read_state(&state_path()) {
        if let Some(record) = state.get("projects").and_then(|p| p.get(project_key(cwd))) {
            choices.add_user_record(record);
        }
    }
    choices
}

/// 記錄選擇：`enabled`、`disabled` 各加進對應清單，同名者從另一個清單移除。
pub(crate) fn record(state: &Path, cwd: &Path, enabled: &[String], disabled: &[String]) -> Result<()> {
    if enabled.is_empty() && disabled.is_empty() {
        return Ok(());
    }
    update(state, cwd, |project| {
        add_names(project, ENABLED, enabled);
        remove_names(project, DISABLED, enabled);
        add_names(project, DISABLED, disabled);
        remove_names(project, ENABLED, disabled);
    })
}

/// 從 `cwd` 的兩個清單移除 `names`；沒有紀錄時不寫檔。
pub(crate) fn clear(state: &Path, cwd: &Path, names: &[String]) -> Result<()> {
    let current = read_state(state)?;
    let project = current.get("projects").and_then(|p| p.get(project_key(cwd)));
    if !project.is_some_and(|p| p.get(ENABLED).is_some() || p.get(DISABLED).is_some()) {
        return Ok(());
    }
    update(state, cwd, |project| {
        remove_names(project, ENABLED, names);
        remove_names(project, DISABLED, names);
    })
}

/// `servers` 中只有專案層核准（因此仍待核准）者，在 stderr 印一行：檔案、名稱、核准方法。
pub(crate) fn print_ignored_notice<'a>(choices: &McpjsonChoices, servers: impl Iterator<Item = &'a String>) {
    let pending: Vec<&String> = servers.filter(|n| choices.verdict(n) == SettingsVerdict::Unset).collect();
    let items: Vec<String> = choices
        .ignored
        .iter()
        .filter_map(|ignored| {
            let names: Vec<&str> = pending.iter().filter(|n| ignored.covers(n)).map(|n| n.as_str()).collect();
            (!names.is_empty()).then(|| format!("{}（{}）", ignored.file.display(), names.join(", ")))
        })
        .collect();
    if !items.is_empty() {
        eprintln!("[mcp] 已忽略專案設定檔對 .mcp.json 伺服器的核准：{}；{}", items.join("、"), HOW_TO_APPROVE);
    }
}

fn update(state: &Path, cwd: &Path, edit: impl FnOnce(&mut Map<String, Value>)) -> Result<()> {
    let mut value = read_state(state)?;
    let root = value.as_object_mut().expect("read_state 只回傳 JSON 物件");
    let projects = object_entry(root, "projects", state)?;
    edit(object_entry(projects, &project_key(cwd), state)?);
    write_atomic(state, &serde_json::to_string_pretty(&value)?)
}

fn add_names(map: &mut Map<String, Value>, key: &str, names: &[String]) {
    if names.is_empty() {
        return;
    }
    let entry = map.entry(key.to_string()).or_insert_with(|| Value::Array(Vec::new()));
    if !entry.is_array() {
        *entry = Value::Array(Vec::new());
    }
    let list = entry.as_array_mut().expect("剛確認為陣列");
    for name in names {
        if !list.iter().any(|v| v.as_str() == Some(name)) {
            list.push(Value::String(name.clone()));
        }
    }
}

#[cfg(test)]
mod tests;
