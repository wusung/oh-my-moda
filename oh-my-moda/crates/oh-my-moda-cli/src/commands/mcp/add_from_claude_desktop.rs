use super::config::{add_entries, load_scope, scope_location, McpServerConfig, Scope};
use anyhow::{bail, Context, Result};
use oh_my_moda_config::mcp_transport::McpTransport;
use std::collections::BTreeMap;
use std::env::consts::OS;
use std::path::{Path, PathBuf};

fn is_supported_platform() -> bool {
    // FR-066-05：僅 Mac 與 WSL 平台可用。
    if OS == "macos" {
        return true;
    }
    if OS == "linux" {
        std::fs::read_to_string("/proc/version")
            .map(|v| v.to_lowercase().contains("microsoft"))
            .unwrap_or(false)
    } else {
        false
    }
}

fn claude_desktop_config_path() -> Option<PathBuf> {
    if OS == "macos" {
        return Some(
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("Library")
                .join("Application Support")
                .join("Claude")
                .join("claude_desktop_config.json"),
        );
    }
    // WSL：與 macOS 相同位置（經 /mnt 或 WSL 路徑存取時視環境而定）。
    if is_wsl() {
        return Some(
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".claude_desktop_config.json"),
        );
    }
    None
}

fn is_wsl() -> bool {
    OS == "linux" && std::fs::read_to_string("/proc/version").map(|v| is_wsl_version(&v)).unwrap_or(false)
}

/// `/proc/version` 內容是否為 WSL 核心（D-158：不分大小寫，WSL 核心字串可能為小寫 `microsoft`）。
fn is_wsl_version(proc_version: &str) -> bool {
    proc_version.to_ascii_lowercase().contains("microsoft")
}

pub(crate) fn run(scope: String) -> Result<()> {
    if !is_supported_platform() {
        bail!(
            "add-from-claude-desktop 僅在 Mac 與 WSL 平台支援（目前為 {}），非支援平台拒絕",
            OS
        );
    }
    let scope = Scope::from_str(&scope)?;
    let config_path = claude_desktop_config_path()
        .ok_or_else(|| anyhow::anyhow!("無法確定 Claude Desktop 設定檔路徑"))?;
    if !config_path.exists() {
        bail!("Claude Desktop 設定檔不存在：{}", config_path.display());
    }
    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let imported = import(scope, &cwd, &config_path)?;
    println!(
        "從 Claude Desktop 匯入 {} 個 MCP 伺服器（scope={}, 檔案：{}）",
        imported,
        scope.as_str(),
        scope_location(scope, &cwd)
    );
    Ok(())
}

/// 把 `config_path` 的伺服器加入 `scope`（一次寫檔），略過已存在的名稱；回傳加入的數量。
fn import(scope: Scope, cwd: &Path, config_path: &Path) -> Result<usize> {
    let content = std::fs::read_to_string(config_path)
        .with_context(|| format!("failed to read Claude Desktop config {}", config_path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&content)
        .with_context(|| format!("invalid Claude Desktop config JSON: {}", config_path.display()))?;
    let servers = value
        .get("mcpServers")
        .and_then(|v| v.as_object())
        .ok_or_else(|| anyhow::anyhow!("Claude Desktop config 缺少 mcpServers"))?;

    let existing = load_scope(scope, cwd)?;
    let mut new = BTreeMap::new();
    for (name, entry) in servers {
        if existing.contains_key(name) {
            continue;
        }
        let command = entry.get("command").and_then(|v| v.as_str()).map(|s| s.to_string());
        let url = entry.get("url").and_then(|v| v.as_str()).map(|s| s.to_string());
        let kind = entry.get("type").and_then(|v| v.as_str()).unwrap_or_default();
        let transport = McpTransport::resolve(kind, command.is_some()).as_str().to_string();
        let args = entry
            .get("args")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let (env, headers) = (string_map(entry, "env"), string_map(entry, "headers"));
        let server = McpServerConfig { transport, command, args, url, env, headers, ..Default::default() };
        new.insert(name.clone(), server);
    }
    add_entries(scope, cwd, &new)?;
    Ok(new.len())
}

/// `entry[key]` 物件中值為字串的項目。
fn string_map(entry: &serde_json::Value, key: &str) -> BTreeMap<String, String> {
    let items = entry.get(key).and_then(|v| v.as_object()).into_iter().flatten();
    items.filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect()
}

#[cfg(test)]
mod tests;
