//! 新條目寫進設定檔的格式，三個範圍相同（D-086 起用於 `.mcp.json`，D-079 擴及 user、local）。
//! 只輸出 Claude Code 的鍵（type、command、args、env、url、headers），省略 null 與空值；
//! 不輸出 `approved`／`rejected`／`scope`（專案伺服器的核准存在 `~/.ommd.json`，
//! 見 `session_load::user_choices`；user、local 不需核准）。
//! OAuth 的 `client_id`／`callback_port` 有值才輸出（沿用既有欄位，不遺失使用者設定）。
//! 讀取仍走 `compat`，舊欄位存在時容忍並忽略。

use super::McpServerConfig;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(super) struct StoredEntry {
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
    headers_helper: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    callback_port: Option<u16>,
}

impl From<&McpServerConfig> for StoredEntry {
    fn from(cfg: &McpServerConfig) -> Self {
        Self {
            transport: cfg.transport.clone(),
            command: cfg.command.clone(),
            args: cfg.args.clone(),
            env: cfg.env.clone(),
            url: cfg.url.clone(),
            headers: cfg.headers.clone(),
            headers_helper: cfg.headers_helper.clone(),
            client_id: cfg.client_id.clone(),
            callback_port: cfg.callback_port,
        }
    }
}
