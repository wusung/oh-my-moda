use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// A single MCP server entry from an `--mcp-config` JSON file.
///
/// Supported shape (Claude Code compatible):
/// ```json
/// { "mcpServers": { "my-server": { "command": "npx", "args": ["-y", "some-mcp-server"], "env": {}, "allowedCommands": ["tool1", "tool2"] } } }
/// ```
/// `url` is accepted for remote (HTTP/SSE) servers in place of `command`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpServerEntry {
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
    /// List of allowed commands in restricted mode.
    #[serde(default, rename = "allowedCommands")]
    pub allowed_commands: Vec<String>,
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
    pub servers: BTreeMap<String, McpServerEntry>,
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
        if !path.exists() {
            anyhow::bail!("--mcp-config file does not exist: {}", path.display());
        }
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read --mcp-config file: {}", path.display()))?;
        Self::from_str(&content)
            .with_context(|| format!("invalid --mcp-config file: {}", path.display()))
    }

    /// Parse a configuration from a JSON string.
    pub fn from_str(content: &str) -> Result<Self> {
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
        Ok(Self {
            servers: raw.mcp_servers,
        })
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

    /// Look up a server by name.
    pub fn get(&self, name: &str) -> Option<&McpServerEntry> {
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
