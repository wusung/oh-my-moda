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
//! - URL 型（`serverUrl`）：隱藏正規化後與 URL 相符的所有 server，不論名稱（FR-115-02）與類型（D-207）；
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
use std::path::PathBuf;

mod allowed;
mod policy_env;
pub(crate) mod url_match;

use crate::mcp_expand::ExpandedServer;
pub use allowed::check_addable;
use allowed::AllowedMcpServers;
use policy_env::PolicyEnv;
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

/// 各層 `deniedMcpServers` 的聯集，以及白名單 `allowedMcpServers`（REQ-295）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeniedMcpServers {
    rules: Vec<DenyReason>,
    allowed: AllowedMcpServers,
    env: PolicyEnv,
    /// 損毀的設定檔（絕對路徑）；其禁止規則未知。
    broken: Vec<PathBuf>,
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

/// 解析 `key` 清單的一個項目；`allowedMcpServers` 共用。
fn parse_entry(source: &SettingsLayer, key: &str, idx: usize, entry: &Value) -> Result<DeniedMcpRule> {
    let at = || format!("{} settings: {}[{}] in {}", source.layer, key, idx, source.path.display());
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
    let (kind, value) = obj.iter().next().expect("len checked");
    match kind.as_str() {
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
    /// 由各層設定檔計算黑名單的聯集（純函式）；不含白名單。形狀錯誤時回含層級、路徑與索引的錯誤。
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
                let rule = parse_entry(source, KEY, idx, entry)?;
                rules.push(DenyReason { layer: source.layer.clone(), rule });
            }
        }
        Ok(Self { rules, env, ..Self::default() })
    }

    /// 讀取 managed 與使用者／專案設定層（與 `Settings::load` 同一組候選路徑）。
    /// 設定檔不存在時略過該層；損毀時記入 [`Self::broken_files`]，呼叫端不得啟動或連線任何
    /// server（FR-115-13）。`deniedMcpServers` 形狀錯誤時回錯誤。
    pub fn load() -> Result<Self> {
        let files = crate::settings::broken_files::read_policy_files();
        let allowed = AllowedMcpServers::from_layers(&files.layers, crate::trust::project_allow_applies())?;
        let policy = Self { broken: files.broken, allowed, ..Self::from_layers(&files.layers)? };
        policy.allowed.log_ignored(&policy.env);
        Ok(policy)
    }

    /// 損毀的設定檔（絕對路徑）；非空時禁止規則不完整。
    pub fn broken_files(&self) -> &[PathBuf] {
        &self.broken
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// server 被隱藏時回傳第一條命中的規則；未命中回 None。
    /// server 端直接用實際連線的展開結果（REQ-299 FR-299-06），政策項目在此展開（FR-115-12）。
    pub fn hidden_reason(&self, name: &str, server: &ExpandedServer) -> Option<&DenyReason> {
        let command = server.command_line();
        self.rules.iter().find(|r| match &r.rule {
            DeniedMcpRule::Name(n) => n == name,
            DeniedMcpRule::Url(pat) => {
                server.configured_url().is_some_and(|u| self.env.expand_url_rule(pat).iter().any(|rule| url_matches(rule, u)))
            }
            // 命令型對所有會啟動命令的 server 生效（D-207：有沒有 url 都一樣），完整陣列逐一相同才命中
            DeniedMcpRule::Command(pat) => {
                pat.len() == command.len()
                    && pat.iter().zip(&command).all(|(p, c)| self.env.expand_rule(p) == *c)
            }
        })
    }

    /// 從 `--mcp-config` 允許清單移除被隱藏的 server，並對每個被隱藏者寫 debug log。
    pub fn filter_mcp_config(&self, mut cfg: crate::mcp::McpConfig) -> crate::mcp::McpConfig {
        cfg.servers.retain(|name, server| !self.hide_and_log(name, server.expanded()));
        cfg
    }

    /// 判定是否隱藏：先檢查黑名單，再檢查白名單（FR-295-04）。
    /// 隱藏時在 `OMMD_DEBUG` 開啟下於 stderr 記錄原因（FR-115-07）。
    pub fn hide_and_log(&self, name: &str, server: &ExpandedServer) -> bool {
        match self.hidden_reason(name, server) {
            Some(reason) => {
                if debug_enabled() {
                    eprintln!("[mcp] server '{}' hidden by policy: {}", name, reason);
                }
                true
            }
            None if !self.allowed.permits(name, server, &self.env) => {
                if debug_enabled() {
                    eprintln!("[mcp] server '{}' hidden by policy: not in allowedMcpServers", name);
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

#[cfg(test)]
mod tests;
