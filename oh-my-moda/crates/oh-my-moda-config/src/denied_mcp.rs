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
//!   支援 `*` 萬用字元（FR-115-10：host 不分大小寫、path 分大小寫、port 依 host 是否含 `*`）。
//! - 命令型（`serverCommand`）：以完整命令陣列精確比對 stdio server（FR-115-11），不比 env。
//! - 層級：managed、custom、user、project 各層的清單取聯集；任何層只能「加拒絕」不能放寬，
//!   因此 project 不得覆寫 managed（FR-115-05、AC-115-05）。名稱、URL、命令並存皆生效，
//!   同時命中以拒絕為準（FR-115-06）。
//! - 其他形狀（字串、未知鍵、兩鍵並存、非字串值、空的 serverCommand 陣列、非字串元素）於載入時
//!   回報含層級與索引的錯誤（AC-115-06）。
//! - `${VAR}` 與 `${VAR:-default}` 在 serverUrl 與 serverCommand 中於比對時展開（AC-115-09）；
//!   serverName 不展開。未設的變數：`${VAR}` 換成空字串，`${VAR:-default}` 換成 default。
//! - 純本地過濾，不發網路請求（NFR-115-01）。每次啟動（或每次 `ommd mcp` 子命令）重新讀取設定檔；
//!   變更 `deniedMcpServers` 後需重啟才生效（NFR-115-03）。

use anyhow::{bail, Result};
use serde_json::Value;
use std::path::Path;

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

/// 展開 `${VAR}` 與 `${VAR:-default}`（serverName 不展開，由呼叫者自行決定）。
/// 未設定的變數：`${VAR}` 換成空字串；`${VAR:-default}` 換成 default。未閉合的 `${` 保留原文。
fn expand_env(s: &str) -> String {
    let mut out = String::new();
    let mut start = 0;
    while let Some(pos) = s[start..].find("${") {
        let abs = start + pos;
        out.push_str(&s[start..abs]);
        let rest = &s[abs + 2..];
        if let Some(end) = rest.find('}') {
            let inner = &rest[..end];
            let (var, default) = match inner.find(":-") {
                Some(k) => (&inner[..k], Some(&inner[k + 2..])),
                None => (inner, None),
            };
            let value = std::env::var(var).ok().filter(|v| !v.is_empty());
            match (value, default) {
                (Some(v), _) => out.push_str(&v),
                (None, _) => out.push_str(default.unwrap_or("")),
            }
            start = abs + 2 + end + 1;
        } else {
            out.push_str("${");
            start = abs + 2;
        }
    }
    out.push_str(&s[start..]);
    out
}

/// 將 URL 拆成 (scheme, host, port, path)。port 為純數字或 `*` 時才拆出，否則歸入 host。
fn split_url(url: &str) -> Option<(&str, &str, &str, &str)> {
    let (scheme, rest) = url.split_once("://")?;
    let cut = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(cut);
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) if p == "*" || (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())) => (h, p),
        _ => (authority, ""),
    };
    Some((scheme, host, port, path))
}

/// `*` 匹配任意字元序列（含空字串與 `/`），其餘字元精確比對。
fn glob_match(pattern: &str, value: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let v: Vec<char> = value.chars().collect();
    let mut pi = 0;
    let mut vi = 0;
    let mut star: Option<usize> = None;
    let mut star_v = 0;
    while vi < v.len() {
        if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            star_v = vi;
            pi += 1;
        } else if pi < p.len() && p[pi] == v[vi] {
            pi += 1;
            vi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            star_v += 1;
            vi = star_v;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// host 版萬用字元比對：雙端皆小寫化後比對。
fn glob_match_ci(pattern: &str, value: &str) -> bool {
    glob_match(&pattern.to_ascii_lowercase(), &value.to_ascii_lowercase())
}

/// serverUrl 比對：不含 `*` 時依 FR-115-09 正規化後精確比對；含 `*` 時依 FR-115-10
/// 比對（host 不分大小寫、path 分大小寫、port 依 host 是否含 `*`）。
/// 政策項目與 server 設定值（candidate）兩邊都先展開 `${VAR}`／`${VAR:-default}`。
fn url_matches(pattern: &str, candidate: &str) -> bool {
    let pattern = expand_env(pattern);
    let candidate = expand_env(candidate);
    if !pattern.contains('*') {
        return normalize_url(&pattern) == normalize_url(&candidate);
    }
    let Some((ps, ph, pp, ppath)) = split_url(&pattern) else {
        return false;
    };
    let Some((cs, ch, cp, cpath)) = split_url(&candidate) else {
        return false;
    };
    // scheme：`*` 比對任意 scheme，否則不分大小寫精確比對
    if ps != "*" && !ps.eq_ignore_ascii_case(cs) {
        return false;
    }
    if ph.contains('*') {
        // host 含 `*` 時 host 做 glob 比對，port 不比較（比對所有 port）
        if !glob_match_ci(ph, ch) {
            return false;
        }
    } else if pp == "*" {
        // port 欄為 `*`：比對所有 port
        if !ph.eq_ignore_ascii_case(ch) {
            return false;
        }
    } else if !ph.eq_ignore_ascii_case(ch) || pp != cp {
        return false;
    }
    ppath.is_empty() || glob_match(ppath, cpath)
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
            // 保留原始字串：${VAR} 展開與正規化皆在 url_matches 比對時進行，
            // 避免正規化把 `${VAR}` 的大小寫改掉。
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
    /// `command` 為 stdio server 的完整命令陣列（command + args），無 url 時為 None。
    /// URL 先交給 `url_matches` 再做 `${VAR}` 展開與正規化，避免正規化把變數名
    /// 大小寫改掉導致展開失敗（AC-115-09）。
    pub fn hidden_reason(
        &self,
        name: &str,
        url: Option<&str>,
        command: Option<&[&str]>,
    ) -> Option<&DenyReason> {
        self.rules.iter().find(|r| match &r.rule {
            DeniedMcpRule::Name(n) => n == name,
            DeniedMcpRule::Url(pat) => {
                let Some(candidate) = url.as_deref() else {
                    return false;
                };
                url_matches(pat, candidate)
            }
            DeniedMcpRule::Command(pat) => {
                // 命令型僅對 stdio server（無 url）生效；政策項目與 server 設定值
                // 兩邊都展開 ${VAR}／${VAR:-default} 後再精確比對（AC-115-09）
                url.is_none()
                    && command.map_or(false, |cmd| {
                        pat.len() == cmd.len()
                            && pat
                                .iter()
                                .zip(cmd)
                                .all(|(pat_elem, cmd_elem)| {
                                    expand_env(pat_elem) == expand_env(cmd_elem)
                                })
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
