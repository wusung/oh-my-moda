//! Integration tests for REQ-052 / SA-052: --strict-mcp-config enforcement.
//!
//! Since SA-305 the model reaches MCP servers only through the individual
//! `mcp__<server>__<tool>` tools (built from `--mcp-config` servers only) and
//! the resource tools, which keep the allow-list check:
//! AC-052-01: configured servers pass the gate; AC-052-02／03: anything else is
//! rejected with an explicit `strict-mcp-config` error naming the server.
//! NFR-052-03: without --strict-mcp-config the wording is the standard one.

use oh_my_moda_agent::tool::mcp_tool::McpHub;
use oh_my_moda_agent::tool::{ReadMcpResourceTool, Tool};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::settings::Settings;
use serde_json::json;
use std::sync::Arc;

const VALID_CONFIG: &str = r#"{
    "mcpServers": {
        "alpha": { "command": "ommd-test-no-such-mcp-command" },
        "beta":  { "url": "https://beta.example.invalid/sse" }
    }
}"#;

fn read_tool(config: McpConfig, strict: bool) -> ReadMcpResourceTool {
    ReadMcpResourceTool::new(McpHub::new(Arc::new(Settings::default()), config, strict, false))
}

async fn read_err(tool: &ReadMcpResourceTool, server: &str) -> String {
    let err = tool.invoke(json!({"server": server, "uri": "file:///etc/hosts"})).await.unwrap_err();
    format!("{:#}", err)
}

// AC-052-01: configured servers pass the allow-list gate (they fail later at
// the transport step, not with the strict refusal).
#[tokio::test]
async fn ac_052_01_only_configured_servers_are_admitted() {
    let tool = read_tool(McpConfig::from_str(VALID_CONFIG).unwrap(), true);
    for server in ["alpha", "beta"] {
        let msg = read_err(&tool, server).await;
        assert!(!msg.contains("strict-mcp-config"), "configured server must pass the gate, got: {}", msg);
    }
}

// AC-052-02: strict mode without --mcp-config loads no servers at all.
#[tokio::test]
async fn ac_052_02_strict_without_config_loads_nothing() {
    let tool = read_tool(McpConfig::empty(), true);
    for server in ["alpha", "anything", ""] {
        let msg = read_err(&tool, server).await;
        assert!(msg.contains("strict-mcp-config"), "strict refusal expected for '{}', got: {}", server, msg);
    }
}

// AC-052-03: strict mode rejects a server that is not in --mcp-config, with an explicit error.
#[tokio::test]
async fn ac_052_03_unlisted_server_is_rejected_with_explicit_error() {
    let tool = read_tool(McpConfig::from_str(VALID_CONFIG).unwrap(), true);
    let msg = read_err(&tool, "evil-server").await;
    assert!(msg.contains("strict-mcp-config"), "expected strict-mcp-config error, got: {}", msg);
    assert!(msg.contains("evil-server"), "error must name the rejected server, got: {}", msg);
    assert!(msg.contains("--mcp-config"), "error must point at --mcp-config, got: {}", msg);
}

// NFR-052-03: without --strict-mcp-config, behavior is the standard (non-strict) path.
#[tokio::test]
async fn nfr_052_03_non_strict_mode_keeps_standard_wording() {
    let tool = read_tool(McpConfig::from_str(VALID_CONFIG).unwrap(), false);
    let msg = read_err(&tool, "alpha").await;
    assert!(!msg.contains("strict-mcp-config"), "non-strict mode must not claim strict mode: {}", msg);
    let tool = read_tool(McpConfig::empty(), false);
    let msg = read_err(&tool, "alpha").await;
    assert!(!msg.contains("strict-mcp-config"), "non-strict mode must not claim strict mode: {}", msg);
    assert!(msg.contains("--mcp-config"), "non-strict error should point at --mcp-config: {}", msg);
}

#[test]
fn resource_tools_use_claude_code_names() {
    let tool = read_tool(McpConfig::empty(), true);
    assert_eq!(tool.name(), "ReadMcpResourceTool");
    assert_eq!(tool.input_schema()["required"], json!(["server", "uri"]));
}
