use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

mod compat;
pub mod local_store;
mod project_file;

/// MCP 伺服器註冊檔的單一伺服器定義（與 ~/.claude.json 頂層 mcpServers 及專案 .mcp.json 相容；
/// 舊檔 ~/.claude/mcp.json 僅保留讀取相容，不寫入、不自動遷移）。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct McpServerConfig {
    /// 傳輸方式：stdio|sse|http|websocket。寫入欄位名為 `type`（與 Claude Code 相同）；
    /// 讀取時 `type` 優先，沒有才讀舊版 `transport`（見 `config/compat.rs`，D-053）。
    #[serde(default, rename = "type")]
    pub transport: String,
    /// stdio 命令
    #[serde(default)]
    pub command: Option<String>,
    /// 命令參數
    #[serde(default)]
    pub args: Vec<String>,
    /// 遠端伺服器 URL（http/sse/websocket）
    #[serde(default)]
    pub url: Option<String>,
    /// 環境變數
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// HTTP/SSE 標頭
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// 所在範圍（local|user|project）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// OAuth client id（非敏感，可寫入設定檔，供 login 建構授權 URL 使用）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// OAuth 回調連接埠（非敏感，可寫入設定檔，供 login 建構 redirect_uri 使用）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub callback_port: Option<u16>,
    /// 是否已核准。false/未設 = 未核准（⏸ Pending approval，不得建立連線）。
    #[serde(default)]
    pub approved: bool,
    /// 專案 `.mcp.json` 伺服器在啟動詢問時被拒絕（D-052）；`reset-project-choices` 清除。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rejected: bool,
}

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
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let content = fs::read_to_string(path)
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
    for (name, cfg) in old {
        servers.entry(name).or_insert(cfg);
    }
    Ok(servers)
}

/// 只讀 user scope 新位置（~/.claude.json），不併入舊檔；供寫入側使用，
/// 避免把舊檔條目自動遷移進新位置。
pub(crate) fn load_user_new_only(cwd: &Path) -> Result<BTreeMap<String, McpServerConfig>> {
    load_config(&config_path_for_scope(Scope::User, cwd))
}

/// scope 寫入前準備：回傳該 scope 條目（供寫入）。user scope 讀取含舊檔相容
/// 僅做重複檢查，寫入只碰新位置（不自動遷移舊檔條目）。名稱在可見集合
/// 已存在則回報錯誤。
pub(crate) fn prepare_add(scope: Scope, cwd: &Path, location: &str, name: &str) -> Result<BTreeMap<String, McpServerConfig>> {
    let (servers, visible) = match scope {
        Scope::User => (load_user_new_only(cwd)?, load_user_scope(cwd)?),
        _ => {
            let s = load_scope(scope, cwd)?;
            (s.clone(), s)
        }
    };
    if visible.contains_key(name) {
        bail!(
            "MCP server '{}' 已存在於 {}（scope={}），請先用 'ommd mcp remove {}' 移除或改用其他名稱",
            name,
            location,
            scope.as_str(),
            name
        );
    }
    Ok(servers)
}

/// 寫入指定範圍的伺服器（local 只改 ~/.ommd.json 的本專案 mcpServers，保留其他鍵；
/// project 只寫 Claude Code 的鍵，D-086）。
pub fn save_scope(scope: Scope, cwd: &Path, servers: &BTreeMap<String, McpServerConfig>) -> Result<()> {
    match scope {
        Scope::Local => local_store::save(cwd, servers),
        Scope::Project => project_file::save(&config_path_for_scope(scope, cwd), servers),
        Scope::User => save_config(&config_path_for_scope(scope, cwd), servers),
    }
}

/// 供輸出顯示的儲存位置（local 附 `projects.<cwd>` 區段）。
pub fn scope_location(scope: Scope, cwd: &Path) -> String {
    let path = config_path_for_scope(scope, cwd);
    match scope {
        Scope::Local => format!("{}（projects.{}）", path.display(), local_store::project_key(cwd)),
        _ => path.display().to_string(),
    }
}

/// 寫入 user scope 配置檔（~/.claude.json）。
/// 只改 `mcpServers`，保留檔內其他所有鍵與未知欄位（讀→改 mcpServers→暫存檔＋rename
/// 原子寫回）；權限沿用原檔；檔不存在時建立只含 mcpServers 的物件。
pub fn save_config(path: &Path, servers: &BTreeMap<String, McpServerConfig>) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create dir {}", parent.display()))?;
    }
    // 不凭空建立空檔：移除最後一條時，新位置不存在則不寫入。
    if servers.is_empty() && !path.exists() {
        return Ok(());
    }
    let mut existing: serde_json::Value = if path.exists() {
        let content = fs::read_to_string(path)
            .with_context(|| format!("failed to read MCP config {}", path.display()))?;
        serde_json::from_str(&content)
            .with_context(|| format!("invalid MCP config JSON: {}", path.display()))?
    } else {
        serde_json::json!({})
    };
    let object = existing
        .as_object_mut()
        .ok_or_else(|| anyhow!("{} 的根節點必須是 JSON 物件", path.display()))?;
    object.insert("mcpServers".to_string(), serde_json::to_value(servers)?);
    let content = serde_json::to_string_pretty(&existing)?;
    // 原子寫回：同目錄暫存檔＋rename，權限沿用原檔（不存在則 0600）。
    let mode = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            path.metadata()
                .ok()
                .and_then(|m| Some(m.permissions().mode()))
                .unwrap_or(0o600)
        }
        #[cfg(not(unix))]
        {
            0o600u32
        }
    };
    write_config_atomic(path, &content, mode)?;
    Ok(())
}

/// 同目錄暫存檔＋rename 原子寫回；寫入前 sync，失敗時清理暫存檔。
fn write_config_atomic(path: &Path, content: &str, mode: u32) -> Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| ".claude.json".to_string());
    let tmp = dir.join(format!("{file_name}.tmp-{}", std::process::id()));
    let result = (|| -> Result<()> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            let mut file = fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(mode)
                .open(&tmp)
                .with_context(|| format!("failed to open {}", tmp.display()))?;
            file.set_permissions(std::fs::Permissions::from_mode(mode))?;
            file.write_all(content.as_bytes())?;
            file.sync_all()?;
        }
        #[cfg(not(unix))]
        {
            let mut file = fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&tmp)
                .with_context(|| format!("failed to open {}", tmp.display()))?;
            file.write_all(content.as_bytes())?;
            file.sync_all()?;
        }
        fs::rename(&tmp, path)
            .with_context(|| format!("failed to rename {} to {}", tmp.display(), path.display()))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// 舊檔 deprecation 訊息每個行程只印一次。
static USER_MCP_DEPRECATION_WARNED: std::sync::Once = std::sync::Once::new();

fn print_user_mcp_deprecation_once(old_path: &Path) {
    USER_MCP_DEPRECATION_WARNED.call_once(|| {
        eprintln!(
            "ommd: MCP user scope 舊檔 {} 仍有伺服器，已不再自動讀寫；ommd user scope 現在於 ~/.claude.json 的頂層 mcpServers（與 Claude Code 一致）。舊檔不會自動遷移，請以 `ommd mcp add -s user <名稱>` 重新加入伺服器。",
            old_path.display()
        );
    });
}

/// 移除 user scope 舊檔（~/.claude/mcp.json）的同名條目；檔不存在或無該名稱則不動作。
/// 舊檔其餘鍵與條目保留，不自動遷移。
pub fn remove_from_old_user_config(name: &str, cwd: &Path) -> Result<()> {
    let old_path = old_user_config_path();
    if !old_path.exists() {
        return Ok(());
    }
    let mut servers = load_config(&old_path)?;
    if servers.remove(name).is_some() {
        save_config(&old_path, &servers)?;
    }
    Ok(())
}

/// 列出所有範圍的伺服器（local → project → user），每項附帶所在 scope，依名稱排序
/// （穩定排序：同名時 local 優先，與 Claude Code 的範圍優先序相同）。
/// 被 `deniedMcpServers` 隱藏者不列出（REQ-115 FR-115-03；原因寫 debug log）。
/// D-086：project 伺服器的 `approved` 依設定層 `enabledMcpjsonServers` 等判定，不信任 `.mcp.json`。
pub fn list_all(cwd: &Path) -> Result<Vec<(Scope, String, McpServerConfig)>> {
    use super::session_load::user_choices;
    use oh_my_moda_config::mcpjson_choices::SettingsVerdict;
    let denied = oh_my_moda_config::denied_mcp::DeniedMcpServers::load()?;
    let choices = user_choices::load(cwd);
    let mut out: Vec<(Scope, String, McpServerConfig)> = Vec::new();
    for scope in [Scope::Local, Scope::Project, Scope::User] {
        for (name, mut cfg) in load_scope(scope, cwd)? {
            if scope == Scope::Project {
                cfg.approved = choices.verdict(&name) == SettingsVerdict::Enabled;
                cfg.rejected = false;
            }
            let command: Vec<&str> = cfg
                .command
                .as_deref()
                .into_iter()
                .chain(cfg.args.iter().map(String::as_str))
                .collect();
            if !denied.hide_and_log(&name, cfg.url.as_deref(), Some(command.as_slice())) {
                out.push((scope, name, cfg));
            }
        }
    }
    out.sort_by(|a, b| a.1.cmp(&b.1));
    let project = out.iter().filter(|(scope, ..)| *scope == Scope::Project).map(|(_, name, _)| name);
    user_choices::print_ignored_notice(&choices, project);
    Ok(out)
}

/// 解析傳輸方式字串。
pub fn parse_transport(s: &str, allow_websocket: bool) -> Result<String> {
    let t = s.to_lowercase();
    match t.as_str() {
        "stdio" | "sse" | "http" => Ok(t),
        "websocket" if allow_websocket => Ok(t),
        _ => bail!(
            "invalid transport '{}': expected one of stdio, sse, http{}",
            s,
            if allow_websocket { ", websocket" } else { "" }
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
