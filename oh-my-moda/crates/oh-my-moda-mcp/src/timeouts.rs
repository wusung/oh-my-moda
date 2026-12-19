use std::time::Duration;

/// Default connection／handshake timeout (Claude Code `MCP_TIMEOUT` default).
pub const DEFAULT_STARTUP_MS: u64 = 30_000;
/// Default per-request timeout for `tools/call`, `tools/list`, `resources/read`.
pub const DEFAULT_REQUEST_MS: u64 = 600_000;

/// Timeouts applied by the MCP client.
///
/// - `startup`: spawning the server plus the `initialize` handshake
///   (override with `MCP_TIMEOUT`, milliseconds).
/// - `request`: each later JSON-RPC request
///   (override with `MCP_TOOL_TIMEOUT`, milliseconds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpTimeouts {
    pub startup: Duration,
    pub request: Duration,
}

impl Default for McpTimeouts {
    fn default() -> Self {
        Self {
            startup: Duration::from_millis(DEFAULT_STARTUP_MS),
            request: Duration::from_millis(DEFAULT_REQUEST_MS),
        }
    }
}

impl McpTimeouts {
    /// Read `MCP_TIMEOUT`／`MCP_TOOL_TIMEOUT` from the process environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Build timeouts from an arbitrary variable lookup. Missing, unparsable
    /// or zero values fall back to the defaults.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let read = |key: &str, default: u64| {
            let ms = lookup(key)
                .and_then(|v| v.trim().parse::<u64>().ok())
                .filter(|ms| *ms > 0)
                .unwrap_or(default);
            Duration::from_millis(ms)
        };
        Self {
            startup: read("MCP_TIMEOUT", DEFAULT_STARTUP_MS),
            request: read("MCP_TOOL_TIMEOUT", DEFAULT_REQUEST_MS),
        }
    }
}
