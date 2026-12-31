//! D-053：local scope 的儲存位置。對應 Claude Code 的 `~/.claude.json`，ommd 使用自己的
//! 使用者狀態檔 `~/.ommd.json`，伺服器寫在 `projects.<cwd 絕對路徑>.mcpServers`。
//! 只讀寫 `~/.ommd.json`，不讀寫 `~/.claude.json`。寫入見 `entry_edit`。

use super::compat::servers_from_value;
use super::McpServerConfig;
use anyhow::{bail, Context, Result};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// ommd 使用者狀態檔：`~/.ommd.json`。
pub fn state_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".ommd.json")
}

/// `projects` 下的鍵：專案目錄的絕對路徑。
pub fn project_key(cwd: &Path) -> String {
    cwd.to_string_lossy().into_owned()
}

/// 讀取 `cwd` 專案的 local scope 伺服器。
pub fn load(cwd: &Path) -> Result<BTreeMap<String, McpServerConfig>> {
    let path = state_path();
    let state = read_state(&path)?;
    let servers = state
        .get("projects")
        .and_then(|p| p.get(project_key(cwd)))
        .and_then(|p| p.get("mcpServers"));
    servers_from_value(servers, &path)
}

/// `cwd` 專案停用的伺服器名稱（`projects.<cwd>.disabledMcpServers`，對所有來源有效）。
/// 讀不到時為空：讀 local scope 時已回報錯誤。
pub fn disabled_servers(cwd: &Path) -> BTreeSet<String> {
    let Ok(state) = read_state(&state_path()) else { return BTreeSet::new() };
    let list = state.get("projects").and_then(|p| p.get(project_key(cwd))).and_then(|p| p.get("disabledMcpServers"));
    list.and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect()
}

/// 讀取狀態檔（不存在回傳空物件；根節點必須是物件）。
pub(in crate::commands::mcp) fn read_state(path: &Path) -> Result<Value> {
    if !oh_my_moda_config::link_registry::exists(path) {
        return Ok(Value::Object(Map::new()));
    }
    let content = oh_my_moda_config::link_registry::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let value: Value = serde_json::from_str(&content)
        .with_context(|| format!("invalid JSON: {}", path.display()))?;
    if !value.is_object() {
        bail!("{} 的根節點必須是 JSON 物件", path.display());
    }
    Ok(value)
}
