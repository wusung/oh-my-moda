use anyhow::{bail, Context, Result};
use oh_my_moda_config::mcp_expand::{server_vars, ExpandedServer, RawServer};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

mod compat;
mod entry_edit;
mod entry_format;
pub mod local_store;

pub(in crate::commands::mcp) use entry_edit::edit_state_project;
pub(crate) use entry_edit::{add_entries, remove_entry, remove_old_user_entry};

/// MCP 伺服器註冊檔的單一伺服器定義（與 ~/.claude.json 頂層 mcpServers 及專案 .mcp.json 相容；
/// 舊檔 ~/.claude/mcp.json 僅保留讀取相容，不寫入、不自動遷移）。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct McpServerConfig {
    /// 傳輸方式：stdio|sse|http|ws。寫入欄位名為 `type`（與 Claude Code 相同）；
    /// 讀取時 `type` 優先，沒有才讀舊版 `transport`（見 `config/compat.rs`，D-053）。
    /// 這是設定原文，可能為空；實際類型用 `raw().transport()`（D-207）。
    #[serde(default, rename = "type")]
    pub transport: String,
    /// stdio 命令
    #[serde(default)]
    pub command: Option<String>,
    /// 命令參數
    #[serde(default)]
    pub args: Vec<String>,
    /// 遠端伺服器 URL（http/sse/ws）
    #[serde(default)]
    pub url: Option<String>,
    /// 環境變數
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// HTTP/SSE 標頭
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// 動態標頭產生命令（`headersHelper`，REQ-396）；stdio 忽略。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers_helper: Option<String>,
    /// 所在範圍（local|user|project）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// OAuth client id（非敏感，可寫入設定檔，供 login 建構授權 URL 使用）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// OAuth 回調連接埠（非敏感，可寫入設定檔，供 login 建構 redirect_uri 使用）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_port: Option<u16>,
    /// 是否已核准。false = 未核准（⏸ Pending approval，不得建立連線）。設定檔中的值不採信，
    /// 由 `list_all` 依範圍決定：user、local 一律核准，project 看設定層。
    #[serde(default)]
    pub approved: bool,
    /// 專案 `.mcp.json` 伺服器在啟動詢問時被拒絕（D-052）；`reset-project-choices` 清除。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rejected: bool,
    /// 工具呼叫的總時間（毫秒）；型別錯誤等值原樣保留，連線時由 mcp crate 忽略並警告（REQ-319 FR-319-09）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout: Option<serde_json::Value>,
    /// 來自 user scope 舊檔（~/.claude/mcp.json）；只供 `list`／`get` 標示來源，不讀寫設定檔。
    #[serde(skip)]
    pub from_old_file: bool,
}

impl McpServerConfig {
    /// 設定原文，供展開與核准畫面使用。
    pub(crate) fn raw(&self) -> RawServer<'_> {
        RawServer {
            kind: &self.transport,
            command: self.command.as_deref(),
            args: &self.args,
            env: &self.env,
            url: self.url.as_deref(),
            headers: &self.headers,
        }
    }
}

/// `list`／`get` 標示舊檔條目的來源。
pub(crate) const OLD_FILE_LABEL: &str = "舊檔 ~/.claude/mcp.json";

/// 伺服器所在的範圍。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Local,
    User,
    Project,
}

impl Scope {
    pub fn from_str(s: &str) -> Result<Self> {
        match s {
            "local" => Ok(Scope::Local),
            "user" => Ok(Scope::User),
            "project" => Ok(Scope::Project),
            _ => bail!(
                "invalid scope '{}': expected one of 'local', 'user', 'project'",
                s
            ),
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            Scope::Local => "local",
            Scope::User => "user",
            Scope::Project => "project",
        }
    }
}

/// 傳回指定範圍的配置檔路徑。
/// - local：~/.ommd.json（`projects.<cwd>.mcpServers`，D-053；對應 Claude Code 的 ~/.claude.json）
/// - project：目前工作目錄的 .mcp.json
/// - user：~/.claude.json 頂層 `mcpServers`（與 Claude Code 一致；舊檔 ~/.claude/mcp.json 僅保留讀取相容）
pub fn config_path_for_scope(scope: Scope, cwd: &Path) -> PathBuf {
    match scope {
        Scope::Local => local_store::state_path(),
        Scope::Project => cwd.join(".mcp.json"),
        Scope::User => dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".claude.json"),
    }
}

/// user scope 舊檔路徑（v0.10.x，僅讀相容，不寫入、不自動遷移）。
fn old_user_config_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".claude")
        .join("mcp.json")
}

/// 讀取配置檔（不存在則回傳空映射）。
pub fn load_config(path: &Path) -> Result<BTreeMap<String, McpServerConfig>> {
    if !oh_my_moda_config::link_registry::exists(path) {
        return Ok(BTreeMap::new());
    }
    let content = oh_my_moda_config::link_registry::read_to_string(path)
        .with_context(|| format!("failed to read MCP config {}", path.display()))?;
    let value: serde_json::Value = serde_json::from_str(&content)
        .with_context(|| format!("invalid MCP config JSON: {}", path.display()))?;
    compat::servers_from_value(value.get("mcpServers"), path)
}

/// 讀取指定範圍的伺服器（local 讀 ~/.ommd.json 的本專案區段，其他讀對應檔案）。
pub fn load_scope(scope: Scope, cwd: &Path) -> Result<BTreeMap<String, McpServerConfig>> {
    match scope {
        Scope::Local => local_store::load(cwd),
        Scope::User => load_user_scope(cwd),
        Scope::Project => load_config(&config_path_for_scope(scope, cwd)),
    }
}

/// user scope 讀取：新位置 `~/.claude.json` 頂層 `mcpServers` 為主，舊檔
/// `~/.claude/mcp.json` 作為 v0.10.x 的讀取相容（同名以新位置為準，不自動遷移）。
/// 舊檔有項目時，每個行程以 stderr 印一次 deprecation。
pub(crate) fn load_user_scope(cwd: &Path) -> Result<BTreeMap<String, McpServerConfig>> {
    let new_path = config_path_for_scope(Scope::User, cwd);
    let old_path = old_user_config_path();
    let mut servers = load_config(&new_path)?;
    let old = load_config(&old_path)?;
    if !old.is_empty() {
        print_user_mcp_deprecation_once(&old_path);
    }
    for (name, mut cfg) in old {
        cfg.from_old_file = true;
        servers.entry(name).or_insert(cfg);
    }
    Ok(servers)
}

/// 新增單一伺服器。名稱在該 scope 的寫入檔已存在則回報錯誤；
/// 寫入只碰新位置，不自動遷移舊檔條目，舊檔同名條目不擋（D-158）。
pub(crate) fn add_server(scope: Scope, cwd: &Path, name: &str, cfg: McpServerConfig) -> Result<()> {
    let writable = match scope {
        Scope::User => load_config(&config_path_for_scope(scope, cwd))?,
        _ => load_scope(scope, cwd)?,
    };
    if writable.contains_key(name) {
        bail!(
            "MCP server '{}' 已存在於 {}（scope={}），請先用 'ommd mcp remove {}' 移除或改用其他名稱",
            name,
            scope_location(scope, cwd),
            scope.as_str(),
            name
        );
    }
    oh_my_moda_config::denied_mcp::check_addable(name, &cfg.raw().expand(&server_vars()))?;
    add_entries(scope, cwd, &BTreeMap::from([(name.to_string(), cfg)]))
}

/// 供輸出顯示的儲存位置（local 附 `projects.<cwd>` 區段）。
pub fn scope_location(scope: Scope, cwd: &Path) -> String {
    let path = config_path_for_scope(scope, cwd);
    match scope {
        Scope::Local => format!("{}（projects.{}）", path.display(), local_store::project_key(cwd)),
        _ => path.display().to_string(),
    }
}

/// 舊檔 deprecation 訊息每個行程只印一次。
static USER_MCP_DEPRECATION_WARNED: std::sync::Once = std::sync::Once::new();

fn print_user_mcp_deprecation_once(old_path: &Path) {
    USER_MCP_DEPRECATION_WARNED.call_once(|| {
        eprintln!(
            "ommd: MCP user scope 舊檔 {} 仍有伺服器；ommd 僅讀取作相容（同名以 ~/.claude.json 為準），不再寫入、不自動遷移。ommd user scope 現在於 ~/.claude.json 的頂層 mcpServers（與 Claude Code 一致）。如需重新加入，請執行 `ommd mcp add -s user <名稱>`，只寫入新位置，舊檔不動。",
            old_path.display()
        );
    });
}

/// 列出的伺服器：`cfg` 為設定原文（顯示用），`expanded` 為展開後的值（連線用）。
#[derive(Debug)]
pub struct ListedServer {
    pub cfg: McpServerConfig,
    pub expanded: ExpandedServer,
}

impl ListedServer {
    /// 設定檔位置，供輸出顯示。
    pub fn origin(&self, scope: Scope, cwd: &Path) -> String {
        if self.cfg.from_old_file { OLD_FILE_LABEL.to_string() } else { scope_location(scope, cwd) }
    }
}

/// [`list_all`] 的結果。
pub struct Listing {
    pub servers: Vec<(Scope, String, ListedServer)>,
    /// 損毀的設定檔；非空時不得啟動或連線任何伺服器（D-179）。
    pub broken_files: Vec<PathBuf>,
}

/// 列出所有範圍的伺服器（local → project → user），每項附帶所在 scope，依名稱排序
/// （穩定排序：同名時 local 優先，與 Claude Code 的範圍優先序相同）。
/// 被 `deniedMcpServers` 隱藏者不列出（REQ-115 FR-115-03；原因寫 debug log）。
/// D-086：project 伺服器的 `approved` 依設定層 `enabledMcpjsonServers` 等判定，不信任 `.mcp.json`；
/// D-079：user、local 由使用者自行加入，一律視為已核准（忽略條目上殘留的 `approved:false`）。
pub fn list_all(cwd: &Path) -> Result<Listing> {
    use super::session_load::user_choices;
    use oh_my_moda_config::mcpjson_choices::SettingsVerdict;
    let denied = oh_my_moda_config::denied_mcp::DeniedMcpServers::load()?;
    let choices = user_choices::load(cwd);
    let vars = server_vars();
    let mut out: Vec<(Scope, String, ListedServer)> = Vec::new();
    for scope in [Scope::Local, Scope::Project, Scope::User] {
        for (name, mut cfg) in load_scope(scope, cwd)? {
            cfg.approved =
                scope != Scope::Project || choices.verdict(&name) == SettingsVerdict::Enabled;
            cfg.rejected = false;
            let expanded = cfg.raw().expand(&vars);
            if !denied.hide_and_log(&name, &expanded) {
                let server = ListedServer { cfg, expanded };
                server.expanded.log_notes(&name, &server.origin(scope, cwd));
                out.push((scope, name, server));
            }
        }
    }
    out.sort_by(|a, b| a.1.cmp(&b.1));
    let project = out.iter().filter(|(scope, ..)| *scope == Scope::Project).map(|(_, name, _)| name);
    user_choices::print_ignored_notice(&choices, project);
    Ok(Listing { servers: out, broken_files: denied.broken_files().to_vec() })
}

/// 解析 `mcp add --transport` 的值，與 Claude Code 相同：stdio、sse、http。
/// WebSocket 只能用 `add-json` 或設定檔的 `"type": "ws"`（D-087）。
pub fn parse_transport(s: &str) -> Result<String> {
    let t = s.to_lowercase();
    match t.as_str() {
        "stdio" | "sse" | "http" => Ok(t),
        _ => bail!(
            "invalid transport '{}': expected one of stdio, sse, http",
            s
        ),
    }
}

/// 解析 "KEY=VALUE" 形式的環境變數條目。
pub fn parse_env_kv(s: &str) -> Result<(String, String)> {
    let (k, v) = s
        .split_once('=')
        .ok_or_else(|| anyhow::anyhow!("invalid --env '{}': expected KEY=VALUE", s))?;
    Ok((k.to_string(), v.to_string()))
}

/// 解析 "K: V" 形式的標頭條目。
pub fn parse_header_kv(s: &str) -> Result<(String, String)> {
    let (k, v) = s
        .split_once(':')
        .ok_or_else(|| anyhow::anyhow!("invalid --header '{}': expected 'K: V'", s))?;
    Ok((k.trim().to_string(), v.trim().to_string()))
}

/// OAuth 憑證檔路徑（僅儲存 access token，絕不儲存 client secret，NFR-066-01）。
fn credentials_path() -> Result<PathBuf> {
    Ok(dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".claude")
        .join("mcp-credentials.json"))
}

/// 讀取 OAuth 憑證（不存在則回傳空映射）。
pub fn load_credentials() -> Result<BTreeMap<String, String>> {
    let path = credentials_path()?;
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("failed to read MCP credentials {}", path.display()))?;
    Ok(serde_json::from_str(&content).unwrap_or_default())
}

/// 寫入 OAuth 憑證（0600 權限）。
pub fn save_credentials(creds: &BTreeMap<String, String>) -> Result<()> {
    let path = credentials_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create dir {}", parent.display()))?;
    }
    let content = serde_json::to_string_pretty(creds)?;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&path)
        .with_context(|| format!("failed to open MCP credentials {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(content.as_bytes())?;
    Ok(())
}

/// 為伺服器儲存 access token（不儲存 client secret）。
pub fn set_token(name: &str, token: &str) -> Result<()> {
    let mut creds = load_credentials()?;
    creds.insert(name.to_string(), token.to_string());
    save_credentials(&creds)
}

/// 移除伺服器的 OAuth 憑證。
pub fn remove_token(name: &str) -> Result<()> {
    let mut creds = load_credentials()?;
    creds.remove(name);
    save_credentials(&creds)
}

/// 讀取伺服器的 access token。
pub fn get_token(name: &str) -> Result<Option<String>> {
    Ok(load_credentials()?.get(name).cloned())
}

#[cfg(test)]
mod tests;
