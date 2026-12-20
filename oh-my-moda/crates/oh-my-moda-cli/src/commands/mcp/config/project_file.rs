//! D-086：專案 `.mcp.json` 的寫入格式。只輸出 Claude Code 的鍵（type、command、args、
//! env、url、headers），省略 null 與空值；不輸出 `approved`／`rejected`／`scope`
//! （核准存在 `.claude/settings.local.json`，見 `session_load::local_choices`）。
//! OAuth 的 `client_id`／`callback_port` 有值才輸出（沿用既有欄位，不遺失使用者設定）。
//! 讀取仍走 `compat`，舊欄位存在時容忍並忽略。

use super::McpServerConfig;
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
struct ProjectEntry {
    #[serde(rename = "type", skip_serializing_if = "String::is_empty")]
    transport: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    command: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    args: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    env: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    headers: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    callback_port: Option<u16>,
}

impl From<&McpServerConfig> for ProjectEntry {
    fn from(cfg: &McpServerConfig) -> Self {
        Self {
            transport: cfg.transport.clone(),
            command: cfg.command.clone(),
            args: cfg.args.clone(),
            env: cfg.env.clone(),
            url: cfg.url.clone(),
            headers: cfg.headers.clone(),
            client_id: cfg.client_id.clone(),
            callback_port: cfg.callback_port,
        }
    }
}

#[derive(Serialize)]
struct ProjectFile {
    #[serde(rename = "mcpServers")]
    servers: BTreeMap<String, ProjectEntry>,
}

/// 寫入專案 `.mcp.json`（建立父目錄）。
pub(super) fn save(path: &Path, servers: &BTreeMap<String, McpServerConfig>) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("failed to create dir {}", parent.display()))?;
    }
    let file = ProjectFile { servers: servers.iter().map(|(k, v)| (k.clone(), v.into())).collect() };
    let content = serde_json::to_string_pretty(&file)?;
    fs::write(path, content).with_context(|| format!("failed to write MCP config {}", path.display()))
}
