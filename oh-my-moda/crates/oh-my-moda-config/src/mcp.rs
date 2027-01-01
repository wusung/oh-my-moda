use crate::mcp_expand::{server_vars, ExpandedServer, RawServer, VarSource};
use crate::mcp_source::McpSource;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

mod plugin;
pub use plugin::PluginDirs;

/// A single MCP server entry from an `--mcp-config` JSON file, as written:
/// `${VAR}` references are not expanded here (see [`McpServer::expanded`]).
///
/// Supported shape (Claude Code compatible):
/// ```json
/// { "mcpServers": { "my-server": { "command": "npx", "args": ["-y", "some-mcp-server"], "env": {}, "allowedCommands": ["tool1", "tool2"] } } }
/// ```
/// `url` is accepted for remote (HTTP/SSE) servers in place of `command`; with
/// both, `type` decides which one is used (see [`crate::mcp_transport`]).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpServerEntry {
    /// `type` as written; `transport` is the key older ommd versions wrote.
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    #[serde(default, rename = "transport")]
    pub legacy_kind: Option<String>,
    /// Command to spawn (stdio transport).
    #[serde(default)]
    pub command: Option<String>,
    /// Arguments for `command`.
    #[serde(default)]
    pub args: Vec<String>,
    /// Environment variables for the spawned command.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// URL for a remote (HTTP/SSE) server.
    #[serde(default)]
    pub url: Option<String>,
    /// HTTP headers for `url`.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// List of allowed commands in restricted mode.
    #[serde(default, rename = "allowedCommands")]
    pub allowed_commands: Vec<String>,
    /// 動態標頭產生命令（`headersHelper`，REQ-396）。只對 `http`/`sse`/`ws` 有效，
    /// stdio 忽略。非字串或空字串時忽略並警告一次。
    #[serde(default)]
    pub headers_helper: Option<String>,
    /// 工具呼叫的總時間（毫秒）。型別不是數字時以原值保留，連線時忽略並警告（見 [`parse_timeout_ms`]）。
    #[serde(default)]
    pub timeout: Option<serde_json::Value>,
}

/// 伺服器 `timeout` 的最小值（毫秒）（REQ-319 FR-319-09）。
pub const MIN_TIMEOUT_MS: u64 = 1000;

/// 伺服器 `timeout`：正整數毫秒且至少 [`MIN_TIMEOUT_MS`]。其他值回傳原因（不含值本身）。
pub fn parse_timeout_ms(value: &serde_json::Value) -> Result<u64, &'static str> {
    match value.as_u64() {
        Some(ms) if ms >= MIN_TIMEOUT_MS => Ok(ms),
        Some(_) => Err("it is less than 1000 ms"),
        None => Err("it is not a positive whole number of milliseconds"),
    }
}

/// A configured server: the text of the configuration and, separately, the
/// expanded values used to connect and to match policies (REQ-299).
#[derive(Debug, Clone, PartialEq)]
pub struct McpServer {
    entry: McpServerEntry,
    expanded: ExpandedServer,
    origin: String,
    /// 來自 `--mcp-config` 檔（`McpConfig::from_file`）。`-p` 與外掛命令等到這類伺服器連上（REQ-319 FR-319-18）。
    flag: bool,
    /// 設定的來源，決定 `headersHelper` 的信任規則（REQ-396）。
    source: McpSource,
    /// 提供此伺服器的外掛名稱；其他來源為 `None`。
    plugin: Option<String>,
}

impl McpServer {
    /// `name` is the server's name and `origin` the configuration file, both used in warnings.
    /// 無效的 `timeout` 在這裡警告一次（所有載入路徑都經過這裡，FR-319-09）。
    pub fn new(name: &str, entry: McpServerEntry, vars: &dyn VarSource, origin: impl Into<String>, source: McpSource) -> Self {
        let origin = origin.into();
        if let Some(Err(reason)) = entry.timeout.as_ref().map(parse_timeout_ms) {
            warn_timeout_once(name, &origin, reason);
        }
        let raw = RawServer {
            kind: entry.kind.as_deref().or(entry.legacy_kind.as_deref()).unwrap_or_default(),
            command: entry.command.as_deref(),
            args: &entry.args,
            env: &entry.env,
            url: entry.url.as_deref(),
            headers: &entry.headers,
        };
        let expanded = raw.expand(vars);
        Self { entry, expanded, origin, flag: false, source, plugin: None }
    }

    /// 是否來自 `--mcp-config`；同名伺服器合併後以實際採用的那一筆為準。
    pub fn is_flag(&self) -> bool {
        self.flag
    }

    /// 設定的來源。
    pub fn source(&self) -> McpSource {
        self.source
    }

    pub(crate) fn mark_flag(&mut self) {
        self.flag = true;
    }

    /// 代理定義內嵌的伺服器（REQ-332）：代理啟動時要等到它連上或逾時。
    pub fn inline(name: &str, entry: McpServerEntry, origin: &str) -> Self {
        let vars = server_vars();
        McpServer::new(name, entry, &vars, origin, McpSource::Agent)
    }

    /// The configuration as written; the only form that may be displayed.
    pub fn entry(&self) -> &McpServerEntry {
        &self.entry
    }

    pub fn expanded(&self) -> &ExpandedServer {
        &self.expanded
    }

    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// 伺服器設定的工具呼叫總時間；沒有或無效時為 None（無效值的警告在解析時已印出）。
    pub fn tool_timeout(&self) -> Option<Duration> {
        let value = self.entry.timeout.as_ref()?;
        parse_timeout_ms(value).ok().map(Duration::from_millis)
    }
}

/// 同一個伺服器的 `timeout` 警告只印一次（同一設定檔會被多次讀取）。
fn warn_timeout_once(server: &str, origin: &str, reason: &str) {
    static WARNED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    let key = format!("{origin}\0{server}");
    if WARNED.get_or_init(Default::default).lock().unwrap().insert(key) {
        eprintln!("warning: MCP server '{server}' in {origin}: ignoring 'timeout' because {reason}");
    }
}

/// Raw on-disk representation of an `--mcp-config` file.
#[derive(Debug, Deserialize)]
struct RawMcpConfig {
    #[serde(default, rename = "mcpServers")]
    mcp_servers: BTreeMap<String, McpServerEntry>,
}

/// Parsed content of an `--mcp-config` file: the allow-list of MCP servers
/// the user explicitly approved.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct McpConfig {
    pub servers: BTreeMap<String, McpServer>,
}

impl McpConfig {
    /// An empty configuration: no MCP servers are allowed.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Load and validate an `--mcp-config` file.
    ///
    /// Returns an error (never a partial config) when the path does not
    /// exist, the file cannot be read, the JSON is invalid, or an entry is
    /// malformed.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !crate::link_registry::exists(path) {
            anyhow::bail!("--mcp-config file does not exist: {}", path.display());
        }
        let content = crate::link_registry::read_to_string(path)
            .with_context(|| format!("failed to read --mcp-config file: {}", path.display()))?;
        let mut cfg = Self::parse(&content, &path.display().to_string())
            .with_context(|| format!("invalid --mcp-config file: {}", path.display()))?;
        cfg.servers.values_mut().for_each(McpServer::mark_flag);
        Ok(cfg)
    }

    /// Parse a configuration from a JSON string.
    pub fn from_str(content: &str) -> Result<Self> {
        Self::parse(content, "--mcp-config")
    }

    fn parse(content: &str, origin: &str) -> Result<Self> {
        let raw: RawMcpConfig = serde_json::from_str(content)
            .context("expected a JSON object with an \"mcpServers\" object")?;
        for (name, entry) in &raw.mcp_servers {
            if entry.command.is_none() && entry.url.is_none() {
                anyhow::bail!(
                    "MCP server '{}' has neither 'command' nor 'url'; each server needs one",
                    name
                );
            }
        }
        let vars = server_vars();
        let servers = raw.mcp_servers.into_iter().map(|(name, entry)| {
            let server = McpServer::new(&name, entry, &vars, origin, McpSource::Flag);
            (name, server)
        });
        Ok(Self { servers: servers.collect() })
    }

    pub fn is_empty(&self) -> bool {
        self.servers.is_empty()
    }

    pub fn len(&self) -> usize {
        self.servers.len()
    }

    /// Names of all configured servers, in sorted order.
    pub fn server_names(&self) -> Vec<&str> {
        self.servers.keys().map(|s| s.as_str()).collect()
    }

    /// Look up a server's configuration, as written, by name.
    pub fn get(&self, name: &str) -> Option<&McpServerEntry> {
        self.server(name).map(McpServer::entry)
    }

    /// Look up a server by name.
    pub fn server(&self, name: &str) -> Option<&McpServer> {
        self.servers.get(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stdio_and_remote_servers() {
        let cfg = McpConfig::from_str(
            r#"{
                "mcpServers": {
                    "local": { "command": "npx", "args": ["-y", "some-mcp-server"], "env": {"KEY": "v"} },
                    "remote": { "url": "https://mcp.example.invalid/sse" }
                }
            }"#,
        )
        .unwrap();
        assert_eq!(cfg.len(), 2);
        assert_eq!(cfg.server_names(), vec!["local", "remote"]);
        assert_eq!(cfg.get("local").unwrap().command.as_deref(), Some("npx"));
        assert_eq!(
            cfg.get("remote").unwrap().url.as_deref(),
            Some("https://mcp.example.invalid/sse")
        );
    }

    #[test]
    fn empty_object_is_empty_config() {
        let cfg = McpConfig::from_str("{}").unwrap();
        assert!(cfg.is_empty());
    }

    #[test]
    fn invalid_json_is_rejected() {
        assert!(McpConfig::from_str("{not json").is_err());
    }

    #[test]
    fn entry_without_command_and_url_is_rejected() {
        let err =
            McpConfig::from_str(r#"{ "mcpServers": { "broken": { "args": [] } } }"#).unwrap_err();
        let msg = format!("{:#}", err);
        assert!(
            msg.contains("broken"),
            "error should name the server: {}",
            msg
        );
    }

    #[test]
    fn missing_file_is_an_error() {
        let path =
            std::env::temp_dir().join(format!("ommd-mcp-missing-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let err = McpConfig::from_file(&path).unwrap_err();
        assert!(format!("{:#}", err).contains("does not exist"));
    }

    #[test]
    fn from_file_roundtrip() {
        let path = std::env::temp_dir().join(format!("ommd-mcp-ok-{}.json", std::process::id()));
        std::fs::write(&path, r#"{ "mcpServers": { "a": { "command": "true" } } }"#).unwrap();
        let cfg = McpConfig::from_file(&path).unwrap();
        assert_eq!(cfg.server_names(), vec!["a"]);
        let _ = std::fs::remove_file(&path);
    }
}
