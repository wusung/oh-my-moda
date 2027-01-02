use std::time::Duration;

/// Default connection／handshake timeout (Claude Code `MCP_TIMEOUT` default).
pub const DEFAULT_STARTUP_MS: u64 = 30_000;
/// Default per-request timeout for everything but `tools/call`.
pub const DEFAULT_REQUEST_MS: u64 = 600_000;
/// Default total limit of one `tools/call` (Claude Code); the idle limit is what normally ends a silent call.
pub const DEFAULT_TOOL_CALL_MS: u64 = 100_000_000;
/// Default HTTP idle limit: no response bytes or progress for this long aborts the call (REQ-319 FR-319-09).
pub const DEFAULT_IDLE_MS: u64 = 300_000;
/// Default idle limit for stdio servers (Claude Code: 30 minutes).
pub const DEFAULT_STDIO_IDLE_MS: u64 = 1_800_000;
/// Smallest non-zero idle limit; smaller values are raised to this (REQ-319 FR-319-09).
const MIN_IDLE_MS: u64 = 1_000;

/// Timeouts applied by the MCP client.
///
/// - `startup`: spawning the server plus the `initialize` handshake
///   (override with `MCP_TIMEOUT`, milliseconds).
/// - `request`: each later JSON-RPC request other than `tools/call`
///   (override with `MCP_TOOL_TIMEOUT`, milliseconds).
/// - `tool_call`: `tools/call` only; `MCP_TOOL_TIMEOUT` overrides it too.
/// - `idle`: HTTP and WebSocket; longest silence (no bytes, no progress) while a
///   request waits (override with `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT`,
///   milliseconds; `0` turns it off, `None` here).
/// - `stdio_idle`: the same for stdio `tools/call`, with its own default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpTimeouts {
    pub startup: Duration,
    pub request: Duration,
    pub tool_call: Duration,
    pub idle: Option<Duration>,
    pub stdio_idle: Option<Duration>,
}

impl Default for McpTimeouts {
    fn default() -> Self {
        Self {
            startup: Duration::from_millis(DEFAULT_STARTUP_MS),
            request: Duration::from_millis(DEFAULT_REQUEST_MS),
            tool_call: Duration::from_millis(DEFAULT_TOOL_CALL_MS),
            idle: Some(Duration::from_millis(DEFAULT_IDLE_MS)),
            stdio_idle: Some(Duration::from_millis(DEFAULT_STDIO_IDLE_MS)),
        }
    }
}

impl McpTimeouts {
    /// Read `MCP_TIMEOUT`／`MCP_TOOL_TIMEOUT`／`CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT` from the process environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Build timeouts from an arbitrary variable lookup. Missing, unparsable
    /// or zero values fall back to the defaults (the idle limit's `0` disables it).
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let read = |key: &str, default: u64| {
            let ms = lookup(key)
                .and_then(|v| v.trim().parse::<u64>().ok())
                .filter(|ms| *ms > 0)
                .unwrap_or(default);
            Duration::from_millis(ms)
        };
        let configured = lookup("CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT").and_then(|v| v.trim().parse::<u64>().ok());
        let idle_or = |default: u64| match configured {
            Some(0) => None,
            Some(ms) => Some(Duration::from_millis(ms.max(MIN_IDLE_MS))),
            None => Some(Duration::from_millis(default)),
        };
        Self {
            startup: read("MCP_TIMEOUT", DEFAULT_STARTUP_MS),
            request: read("MCP_TOOL_TIMEOUT", DEFAULT_REQUEST_MS),
            tool_call: read("MCP_TOOL_TIMEOUT", DEFAULT_TOOL_CALL_MS),
            idle: idle_or(DEFAULT_IDLE_MS),
            stdio_idle: idle_or(DEFAULT_STDIO_IDLE_MS),
        }
    }
}

#[cfg(test)]
mod tests;
