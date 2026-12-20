//! D-053：MCP 伺服器條目的欄位相容。寫入一律用 `type`（與 Claude Code 相同）；
//! 讀取時 `type` 優先，沒有 `type` 才讀舊版 `transport`。

use super::McpServerConfig;
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// 將 `mcpServers` 物件轉成伺服器映射；`None` 視為空。`origin` 只用於錯誤訊息。
pub(super) fn servers_from_value(
    servers: Option<&Value>,
    origin: &Path,
) -> Result<BTreeMap<String, McpServerConfig>> {
    let mut out = BTreeMap::new();
    let Some(servers) = servers else {
        return Ok(out);
    };
    let Some(obj) = servers.as_object() else {
        bail!("invalid MCP config JSON: {}（mcpServers 必須是物件）", origin.display());
    };
    for (name, entry) in obj {
        let cfg: McpServerConfig = serde_json::from_value(normalize_type_field(entry.clone()))
            .with_context(|| {
                format!("invalid MCP server '{}' in {}", name, origin.display())
            })?;
        out.insert(name.clone(), cfg);
    }
    Ok(out)
}

/// `type` 優先；沒有 `type` 時把舊版 `transport` 改名為 `type`。
fn normalize_type_field(mut entry: Value) -> Value {
    if let Some(map) = entry.as_object_mut() {
        let legacy = map.remove("transport");
        if !map.contains_key("type") {
            if let Some(t) = legacy {
                map.insert("type".to_string(), t);
            }
        }
    }
    entry
}
