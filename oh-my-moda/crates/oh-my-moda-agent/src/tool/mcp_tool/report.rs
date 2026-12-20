//! SA-305 FR-287-06：MCP 工具註冊失敗一律寫 stderr 一行（server＋原因）；
//! 偵錯模式（`--debug`／`--debug=mcp`，REQ-016）或 `OMMD_DEBUG` 開啟時另寫完整細節。
//! stdout 與 `--output-format json` 不受影響。

use super::adapter::McpServerTool;
use oh_my_moda_config::mcp::McpServerEntry;

fn env_debug_enabled() -> bool {
    oh_my_moda_config::env::lookup_env("OMMD_DEBUG").is_some_and(|v| !v.is_empty())
}

/// Detail line: `--debug` category `mcp` (REQ-016), else `OMMD_DEBUG`.
pub(crate) fn debug(line: &str) {
    if oh_my_moda_config::debug::enabled_for("mcp") {
        oh_my_moda_config::debug::log("mcp", line);
    } else if env_debug_enabled() {
        eprintln!("ommd: debug: {line}");
    }
}

/// Start／initialize／`tools/list` failed: the server registers no tools.
pub(crate) fn server_failed(server: &str, entry: Option<&McpServerEntry>, err: &anyhow::Error) {
    eprintln!("ommd: MCP server \"{server}\" failed: {err:#}");
    if let Some(entry) = entry {
        debug(&format!(
            "MCP server \"{server}\": command={:?} args={:?} url={:?}; error: {err:?}",
            entry.command, entry.args, entry.url
        ));
    }
}

/// `list_changed` refresh failed: the previous tools stay registered.
pub(crate) fn refresh_failed(server: &str, err: &anyhow::Error) {
    eprintln!("ommd: MCP server \"{server}\" tools/list refresh failed (keeping previous tools): {err:#}");
}

pub(crate) fn nameless_tool(server: &str) {
    eprintln!("ommd: MCP server \"{server}\": tools/list entry without a name ignored");
}

/// FR-287-07: every tool mapping to `name` is dropped.
pub(crate) fn name_conflict(name: &str, tools: &[McpServerTool]) {
    let sources: Vec<String> =
        tools.iter().map(|t| format!("\"{}\" (server \"{}\")", t.raw_name(), t.server())).collect();
    eprintln!(
        "ommd: MCP tool name conflict: {} all map to \"{name}\"; none of them is registered",
        sources.join(", ")
    );
}

/// Lead OQ-3: name longer than this endpoint accepts.
pub(crate) fn name_too_long(tool: &McpServerTool, len: usize, limit: usize) {
    eprintln!(
        "ommd: MCP server \"{}\" tool \"{}\" not registered: normalized name is {len} characters, over this endpoint's {limit}-character limit",
        tool.server(),
        tool.raw_name()
    );
}
