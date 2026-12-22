//! D-053：local scope 的儲存位置。對應 Claude Code 的 `~/.claude.json`，ommd 使用自己的
//! 使用者狀態檔 `~/.ommd.json`，伺服器寫在 `projects.<cwd 絕對路徑>.mcpServers`。
//! 只讀寫 `~/.ommd.json`，不讀寫 `~/.claude.json`。寫入保留檔內其他鍵，
//! 以同目錄暫存檔＋rename 原子寫入，權限 0600。

use super::compat::servers_from_value;
use super::McpServerConfig;
use anyhow::{bail, Context, Result};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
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
    load_from(&state_path(), cwd)
}

/// 寫入 `cwd` 專案的 local scope 伺服器。
pub fn save(cwd: &Path, servers: &BTreeMap<String, McpServerConfig>) -> Result<()> {
    save_to(&state_path(), cwd, servers)
}

pub(super) fn load_from(path: &Path, cwd: &Path) -> Result<BTreeMap<String, McpServerConfig>> {
    let state = read_state(path)?;
    let servers = state
        .get("projects")
        .and_then(|p| p.get(project_key(cwd)))
        .and_then(|p| p.get("mcpServers"));
    servers_from_value(servers, path)
}

pub(super) fn save_to(
    path: &Path,
    cwd: &Path,
    servers: &BTreeMap<String, McpServerConfig>,
) -> Result<()> {
    let mut state = read_state(path)?;
    let root = state
        .as_object_mut()
        .expect("read_state 只回傳 JSON 物件");
    let projects = object_entry(root, "projects", path)?;
    let project = object_entry(projects, &project_key(cwd), path)?;
    project.insert("mcpServers".to_string(), serde_json::to_value(servers)?);
    write_atomic(path, &serde_json::to_string_pretty(&state)?)
}

/// 讀取狀態檔（不存在回傳空物件；根節點必須是物件）。
pub(in crate::commands::mcp) fn read_state(path: &Path) -> Result<Value> {
    if !path.exists() {
        return Ok(Value::Object(Map::new()));
    }
    let content = fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let value: Value = serde_json::from_str(&content)
        .with_context(|| format!("invalid JSON: {}", path.display()))?;
    if !value.is_object() {
        bail!("{} 的根節點必須是 JSON 物件", path.display());
    }
    Ok(value)
}

/// 取得（必要時建立）子物件；既有值不是物件時報錯，不覆寫使用者資料。
pub(in crate::commands::mcp) fn object_entry<'a>(
    parent: &'a mut Map<String, Value>,
    key: &str,
    path: &Path,
) -> Result<&'a mut Map<String, Value>> {
    let entry = parent
        .entry(key.to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    match entry.as_object_mut() {
        Some(obj) => Ok(obj),
        None => bail!("{} 的 '{}' 不是 JSON 物件，拒絕覆寫", path.display(), key),
    }
}

/// 同目錄暫存檔＋rename 原子寫入，權限 0600。
pub(in crate::commands::mcp) fn write_atomic(path: &Path, content: &str) -> Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir).with_context(|| format!("failed to create dir {}", dir.display()))?;
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| ".ommd.json".to_string());
    let tmp = dir.join(format!("{file_name}.tmp-{}", std::process::id()));
    let result = write_private(&tmp, content).and_then(|()| {
        fs::rename(&tmp, path)
            .with_context(|| format!("failed to rename {} to {}", tmp.display(), path.display()))
    });
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn write_private(path: &Path, content: &str) -> Result<()> {
    let mut options = fs::OpenOptions::new();
    options.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .with_context(|| format!("failed to open {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests;
