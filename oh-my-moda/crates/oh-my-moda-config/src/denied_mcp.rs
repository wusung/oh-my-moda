//! REQ-115：`deniedMcpServers` 名稱型／URL 型語義。
//!
//! 設定形狀（對齊 Claude Code managed settings）：
//! ```json
//! { "deniedMcpServers": [ { "serverName": "example" }, { "serverUrl": "https://host/mcp" } ] }
//! ```
//! - 名稱型（`serverName`）：只隱藏名稱完全相符的 server（FR-115-01），同 URL 的其他 server 不受影響。
//! - URL 型（`serverUrl`）：隱藏 URL（正規化後）相符的所有 server，不論名稱（FR-115-02）。
//! - 層級：managed、custom、user、project 各層的清單取聯集；任何層只能「加拒絕」不能放寬，
//!   因此 project 不得覆寫 managed（FR-115-05、AC-115-05）。名稱與 URL 並存皆生效，
//!   同時命中以拒絕為準（FR-115-06）。
//! - 其他形狀（字串、未知鍵、兩鍵並存、非字串值）於載入時回報含層級與索引的錯誤。
//! - 純本地過濾，不發網路請求（NFR-115-01）；比對為精確字串比對，URL 只把 scheme 與 host
//!   小寫化並去除結尾 `/`（NFR-115-02）。
//! - 每次啟動（或每次 `ommd mcp` 子命令）重新讀取設定檔；變更 `deniedMcpServers` 後需重啟
//!   才生效（NFR-115-03 明示需重啟）。

use anyhow::{bail, Result};
use serde_json::Value;
use std::path::Path;

const KEY: &str = "deniedMcpServers";

/// 單一拒絕規則。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeniedMcpRule {
    /// 名稱型：精確比對 server 名稱。
    Name(String),
    /// URL 型：已正規化的 URL。
    Url(String),
}

/// 某 server 被政策隱藏的原因（供 debug log 區分「被政策隱藏」與「不存在」，FR-115-07）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenyReason {
    /// 規則來源層（managed／custom／user／project）。
    pub layer: String,
    pub rule: DeniedMcpRule,
}

impl std::fmt::Display for DenyReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.rule {
            DeniedMcpRule::Name(n) => write!(f, "deniedMcpServers serverName '{}' ({} settings)", n, self.layer),
            DeniedMcpRule::Url(u) => write!(f, "deniedMcpServers serverUrl '{}' ({} settings)", u, self.layer),
        }
    }
}

/// 各層 `deniedMcpServers` 的聯集。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeniedMcpServers {
    rules: Vec<DenyReason>,
}

/// URL 正規化：scheme 與 host 小寫化、去除結尾 `/`；其餘保持原樣（精確比對）。
pub fn normalize_url(url: &str) -> String {
    let url = url.trim();
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.trim_end_matches('/').to_string();
    };
    let split = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(split);
    let authority = match authority.rsplit_once('@') {
        Some((userinfo, host)) => format!("{}@{}", userinfo, host.to_ascii_lowercase()),
        None => authority.to_ascii_lowercase(),
    };
    let joined = format!("{}://{}{}", scheme.to_ascii_lowercase(), authority, tail);
    joined.trim_end_matches('/').to_string()
}

fn parse_entry(layer: &str, idx: usize, entry: &Value) -> Result<DeniedMcpRule> {
    let at = || format!("{} settings: {}[{}]", layer, KEY, idx);
    let Some(obj) = entry.as_object() else {
        bail!("{}: expected an object {{\"serverName\": ...}} or {{\"serverUrl\": ...}}, got {}", at(), entry);
    };
    if obj.len() != 1 {
        bail!("{}: expected exactly one key (serverName or serverUrl), got {}", at(), entry);
    }
    let (key, value) = obj.iter().next().expect("len checked");
    let Some(s) = value.as_str().filter(|s| !s.trim().is_empty()) else {
        bail!("{}: '{}' must be a non-empty string, got {}", at(), key, value);
    };
    match key.as_str() {
        "serverName" => Ok(DeniedMcpRule::Name(s.to_string())),
        "serverUrl" => Ok(DeniedMcpRule::Url(normalize_url(s))),
        other => bail!("{}: unsupported key '{}' (expected serverName or serverUrl)", at(), other),
    }
}

impl DeniedMcpServers {
    /// 由 (layer, 設定值) 清單計算聯集（純函式）。形狀錯誤時回含層級與索引的錯誤。
    pub fn from_layers(layers: &[(String, Value)]) -> Result<Self> {
        let mut rules = Vec::new();
        for (layer, value) in layers {
            let Some(list) = value.get(KEY) else { continue };
            if list.is_null() {
                continue;
            }
            let Some(items) = list.as_array() else {
                bail!("{} settings: {} must be an array, got {}", layer, KEY, list);
            };
            for (idx, entry) in items.iter().enumerate() {
                let rule = parse_entry(layer, idx, entry)?;
                rules.push(DenyReason { layer: layer.clone(), rule });
            }
        }
        Ok(Self { rules })
    }

    /// 讀取 managed 與使用者／專案設定層（與 `HooksGate::load` 同一組候選路徑）。
    /// 設定檔不存在或無法解析時略過該層；`deniedMcpServers` 形狀錯誤時回錯誤。
    pub fn load() -> Result<Self> {
        let mut paths = crate::settings::candidate_settings_paths();
        if let Some(managed) = crate::settings::resolve_managed_settings() {
            paths.push(managed);
        }
        let layers: Vec<(String, Value)> = paths
            .into_iter()
            .filter_map(|(layer, path)| read_value(&path).map(|v| (layer, v)))
            .collect();
        Self::from_layers(&layers)
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// server 被隱藏時回傳第一條命中的規則；未命中回 None。
    pub fn hidden_reason(&self, name: &str, url: Option<&str>) -> Option<&DenyReason> {
        let url = url.map(normalize_url);
        self.rules.iter().find(|r| match &r.rule {
            DeniedMcpRule::Name(n) => n == name,
            DeniedMcpRule::Url(u) => url.as_deref() == Some(u.as_str()),
        })
    }

    pub fn is_hidden(&self, name: &str, url: Option<&str>) -> bool {
        self.hidden_reason(name, url).is_some()
    }

    /// 從 `--mcp-config` 允許清單移除被隱藏的 server，並對每個被隱藏者寫 debug log。
    pub fn filter_mcp_config(&self, cfg: crate::mcp::McpConfig) -> crate::mcp::McpConfig {
        let servers = cfg
            .servers
            .into_iter()
            .filter(|(name, entry)| !self.hide_and_log(name, entry.url.as_deref()))
            .collect();
        crate::mcp::McpConfig { servers }
    }

    /// 判定是否隱藏；隱藏時在 `OMMD_DEBUG` 開啟下於 stderr 記錄原因（FR-115-07）。
    pub fn hide_and_log(&self, name: &str, url: Option<&str>) -> bool {
        match self.hidden_reason(name, url) {
            Some(reason) => {
                if debug_enabled() {
                    eprintln!("[mcp] server '{}' hidden by policy: {}", name, reason);
                }
                true
            }
            None => false,
        }
    }
}

fn debug_enabled() -> bool {
    crate::env::lookup_env("OMMD_DEBUG").is_some_and(|v| !v.is_empty())
}

/// 讀取 JSON／YAML 設定檔；不存在或無法解析時回 None。
fn read_value(path: &Path) -> Option<Value> {
    let content = std::fs::read_to_string(path).ok()?;
    serde_yaml::from_str::<Value>(&content).ok()
}

#[cfg(test)]
mod tests;
