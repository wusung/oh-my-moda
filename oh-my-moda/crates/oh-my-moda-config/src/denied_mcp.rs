//! REQ-115：`deniedMcpServers` 名稱型／URL 型／命令型語義。
//!
//! 設定形狀（對齊 Claude Code managed settings）：
//! ```json
//! { "deniedMcpServers": [
//!   { "serverName": "example" },
//!   { "serverUrl": "https://host/mcp" },
//!   { "serverCommand": ["python", "/usr/local/bin/unapproved-server.py"] }
//! ] }
//! ```
//! - 名稱型（`serverName`）：只隱藏名稱完全相符的 server（FR-115-01），同 URL 的其他 server 不受影響。
//! - URL 型（`serverUrl`）：隱藏正規化後與 URL 相符的所有 server，不論名稱（FR-115-02）；
//!   所有規則共用一套比對，可含 `*`（FR-115-09、FR-115-10，見 `url_match`）。
//! - 命令型（`serverCommand`）：以完整命令陣列精確比對 stdio server（FR-115-11），不比 env。
//! - 層級：managed、custom、user、project 各層的清單取聯集；任何層只能「加拒絕」不能放寬，
//!   因此 project 不得覆寫 managed（FR-115-05、AC-115-05）。名稱、URL、命令並存皆生效，
//!   同時命中以拒絕為準（FR-115-06）。
//! - 其他形狀（字串、未知鍵、兩鍵並存、非字串值、空的 serverCommand 陣列、非字串元素）於載入時
//!   回報含層級、設定檔完整路徑與索引的錯誤（AC-115-06）。
//! - `${VAR}` 與 `${VAR:-default}` 在 serverUrl 與 serverCommand 中於比對時展開（FR-115-12，
//!   變數來源見 `policy_env`）；serverName 不展開。
//! - 純本地過濾，不發網路請求（NFR-115-01）。每次啟動（或每次 `ommd mcp` 子命令）重新讀取設定檔；
//!   變更 `deniedMcpServers` 後需重啟才生效（NFR-115-03）。

use anyhow::{bail, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

mod policy_env;
mod url_match;

use policy_env::{expand_server, PolicyEnv};
use url_match::url_matches;

const KEY: &str = "deniedMcpServers";

/// 單一拒絕規則。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeniedMcpRule {
    /// 名稱型：精確比對 server 名稱（不做環境變數展開）。
    Name(String),
    /// URL 型：可能含 `*` 萬用字元的 URL 模式。
    Url(String),
    /// 命令型：stdio server 的完整命令陣列，精確比對（不比 env）。
    Command(Vec<String>),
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
            DeniedMcpRule::Command(cmd) => {
                write!(f, "deniedMcpServers serverCommand '{}' ({} settings)", cmd.join(" "), self.layer)
            }
        }
    }
}

/// 各層 `deniedMcpServers` 的聯集。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeniedMcpServers {
    rules: Vec<DenyReason>,
    env: PolicyEnv,
}

/// 一個已讀入的設定檔。
#[derive(Debug, Clone)]
pub struct SettingsLayer {
    /// managed／custom／local／project／user。
    pub layer: String,
    /// 設定檔完整路徑，用於錯誤訊息。
    pub path: PathBuf,
    pub value: Value,
}

fn parse_entry(source: &SettingsLayer, idx: usize, entry: &Value) -> Result<DeniedMcpRule> {
    let at = || format!("{} settings: {}[{}] in {}", source.layer, KEY, idx, source.path.display());
    let Some(obj) = entry.as_object() else {
        bail!(
            "{}: expected an object {{\"serverName\": ...}}, {{\"serverUrl\": ...}} or {{\"serverCommand\": [...]}}, got {}",
            at(),
            entry
        );
    };
    if obj.len() != 1 {
        bail!("{}: expected exactly one key (serverName, serverUrl or serverCommand), got {}", at(), entry);
    }
    let (key, value) = obj.iter().next().expect("len checked");
    match key.as_str() {
        "serverName" => {
            let Some(s) = value.as_str().filter(|s| !s.trim().is_empty()) else {
                bail!("{}: 'serverName' must be a non-empty string, got {}", at(), value);
            };
            Ok(DeniedMcpRule::Name(s.to_string()))
        }
        "serverUrl" => {
            let Some(s) = value.as_str().filter(|s| !s.trim().is_empty()) else {
                bail!("{}: 'serverUrl' must be a non-empty string, got {}", at(), value);
            };
            // 保留原始字串：比對時先展開 ${VAR} 再正規化，避免變數名的大小寫被改掉。
            Ok(DeniedMcpRule::Url(s.to_string()))
        }
        "serverCommand" => {
            let Some(items) = value.as_array() else {
                bail!("{}: 'serverCommand' must be a non-empty array of strings, got {}", at(), value);
            };
            if items.is_empty() {
                bail!("{}: 'serverCommand' must be a non-empty array of strings, got {}", at(), value);
            }
            let mut cmd = Vec::with_capacity(items.len());
            for (idx, item) in items.iter().enumerate() {
                let Some(item_str) = item.as_str().filter(|s| !s.trim().is_empty()) else {
                    bail!("{}: 'serverCommand[{}]' must be a non-empty string, got {}", at(), idx, item);
                };
                cmd.push(item_str.to_string());
            }
            Ok(DeniedMcpRule::Command(cmd))
        }
        other => bail!("{}: unsupported key '{}' (expected serverName, serverUrl or serverCommand)", at(), other),
    }
}

impl DeniedMcpServers {
    /// 由各層設定檔計算聯集（純函式）。形狀錯誤時回含層級、路徑與索引的錯誤。
    pub fn from_layers(layers: &[SettingsLayer]) -> Result<Self> {
        let mut rules = Vec::new();
        let mut env = PolicyEnv::default();
        for source in layers {
            env.add_layer(&source.layer, &source.value);
            let Some(list) = source.value.get(KEY) else { continue };
            if list.is_null() {
                continue;
            }
            let Some(items) = list.as_array() else {
                bail!("{} settings: {} in {} must be an array, got {}", source.layer, KEY, source.path.display(), list);
            };
            for (idx, entry) in items.iter().enumerate() {
                let rule = parse_entry(source, idx, entry)?;
                rules.push(DenyReason { layer: source.layer.clone(), rule });
            }
        }
        Ok(Self { rules, env })
    }

    /// 讀取 managed 與使用者／專案設定層（與 `HooksGate::load` 同一組候選路徑）。
    /// 設定檔不存在或無法解析時略過該層；`deniedMcpServers` 形狀錯誤時回錯誤。
    pub fn load() -> Result<Self> {
        let mut paths = crate::settings::candidate_settings_paths();
        if let Some(managed) = crate::settings::resolve_managed_settings() {
            paths.push(managed);
        }
        let layers: Vec<SettingsLayer> = paths
            .into_iter()
            .filter_map(|(layer, path)| {
                let value = read_value(&path)?;
                // 專案層候選路徑是相對路徑；錯誤訊息要顯示完整路徑
                let path = std::path::absolute(&path).unwrap_or(path);
                Some(SettingsLayer { layer, path, value })
            })
            .collect();
        Self::from_layers(&layers)
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// server 被隱藏時回傳第一條命中的規則；未命中回 None。
    /// `command` 為 stdio server 的完整命令陣列（command + args），無 url 時為 None。
    /// 政策項目與 server 設定值兩邊都先展開 `${VAR}` 再比對（FR-115-12）。
    pub fn hidden_reason(
        &self,
        name: &str,
        url: Option<&str>,
        command: Option<&[&str]>,
    ) -> Option<&DenyReason> {
        self.rules.iter().find(|r| match &r.rule {
            DeniedMcpRule::Name(n) => n == name,
            DeniedMcpRule::Url(pat) => {
                url.is_some_and(|u| url_matches(&self.env.expand_rule(pat), &expand_server(u)))
            }
            // 命令型僅對 stdio server（無 url）生效，完整陣列逐一相同才命中
            DeniedMcpRule::Command(pat) => {
                url.is_none()
                    && command.is_some_and(|cmd| {
                        pat.len() == cmd.len()
                            && pat.iter().zip(cmd).all(|(p, c)| self.env.expand_rule(p) == expand_server(c))
                    })
            }
        })
    }

    pub fn is_hidden(&self, name: &str, url: Option<&str>, command: Option<&[&str]>) -> bool {
        self.hidden_reason(name, url, command).is_some()
    }

    /// 從 `--mcp-config` 允許清單移除被隱藏的 server，並對每個被隱藏者寫 debug log。
    pub fn filter_mcp_config(&self, cfg: crate::mcp::McpConfig) -> crate::mcp::McpConfig {
        let servers = cfg
            .servers
            .into_iter()
            .filter(|(name, entry)| {
                let command: Vec<&str> = entry
                    .command
                    .as_deref()
                    .into_iter()
                    .chain(entry.args.iter().map(String::as_str))
                    .collect();
                !self.hide_and_log(name, entry.url.as_deref(), Some(command.as_slice()))
            })
            .collect();
        crate::mcp::McpConfig { servers }
    }

    /// 判定是否隱藏；隱藏時在 `OMMD_DEBUG` 開啟下於 stderr 記錄原因（FR-115-07）。
    pub fn hide_and_log(
        &self,
        name: &str,
        url: Option<&str>,
        command: Option<&[&str]>,
    ) -> bool {
        match self.hidden_reason(name, url, command) {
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
