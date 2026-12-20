use super::config::{load_scope, save_scope, scope_location, McpServerConfig, Scope};
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::env::consts::OS;
use std::path::PathBuf;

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
    OS == "linux" && std::fs::read_to_string("/proc/version").map(|v| v.contains("Microsoft")).unwrap_or(false)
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
    let content = std::fs::read_to_string(&config_path)
        .with_context(|| format!("failed to read Claude Desktop config {}", config_path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&content)
        .with_context(|| format!("invalid Claude Desktop config JSON: {}", config_path.display()))?;
    let servers = value
        .get("mcpServers")
        .and_then(|v| v.as_object())
        .ok_or_else(|| anyhow::anyhow!("Claude Desktop config 缺少 mcpServers"))?;

    let cwd = std::env::current_dir().context("failed to get current directory")?;
    let location = scope_location(scope, &cwd);
    let mut servers_map = load_scope(scope, &cwd)?;
    let mut imported = 0;
    for (name, entry) in servers {
        if servers_map.contains_key(name) {
            continue;
        }
        let command = entry.get("command").and_then(|v| v.as_str()).map(|s| s.to_string());
        let url = entry.get("url").and_then(|v| v.as_str()).map(|s| s.to_string());
        let transport = if url.is_some() { "http" } else { "stdio" }.to_string();
        let args = entry
            .get("args")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let env = entry
            .get("env")
            .and_then(|v| v.as_object())
            .map(|obj| {
                obj.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect::<BTreeMap<_, _>>()
            })
            .unwrap_or_default();
        servers_map.insert(
            name.clone(),
            McpServerConfig {
                transport,
                command,
                args,
                url,
                env,
                headers: BTreeMap::new(),
                scope: Some(scope.as_str().to_string()),
                approved: true,
                rejected: false,
                client_id: None,
                callback_port: None,
            },
        );
        imported += 1;
    }
    save_scope(scope, &cwd, &servers_map)
        .with_context(|| format!("failed to write MCP config {}", location))?;
    println!("從 Claude Desktop 匯入 {} 個 MCP 伺服器（scope={}, 檔案：{}）", imported, scope.as_str(), location);
    Ok(())
}
