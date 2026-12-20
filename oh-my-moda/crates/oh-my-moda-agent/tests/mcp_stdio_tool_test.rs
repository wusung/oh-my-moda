//! D-036／SA-305: stdio MCP servers reached through the individual
//! `mcp__<server>__<tool>` tools and the resource tools (oh-my-moda-mcp).

use oh_my_moda_agent::tool::mcp_tool::{sync_tools, McpHub, McpHubEntry};
use oh_my_moda_agent::tool::Tool;
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_mcp::McpTimeouts;
use oh_my_moda_model::traits::ANTHROPIC_TOOL_NAME_MAX;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

async fn tools() -> HashMap<String, Arc<dyn Tool>> {
    let cfg = json!({"mcpServers": {
        "t": {"command": "python3", "args": ["-I", FAKE]},
        "web": {"url": "https://mcp.example.invalid/mcp"}
    }});
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10) };
    let hub = McpHub::with_timeouts(Arc::new(Settings::default()), McpConfig::from_str(&cfg.to_string()).unwrap(), false, false, timeouts);
    let mut map: HashMap<String, Arc<dyn Tool>> = HashMap::new();
    map.insert("mcp".into(), Arc::new(McpHubEntry(hub)));
    sync_tools(&mut map, ANTHROPIC_TOOL_NAME_MAX).await;
    map
}

#[tokio::test]
async fn individual_tools_are_registered_and_url_server_is_skipped() {
    let map = tools().await;
    for name in ["mcp__t__echo", "mcp__t__fail", "mcp__t__sleep", "mcp__t__die", "ListMcpResourcesTool", "ReadMcpResourceTool"] {
        assert!(map.contains_key(name), "{name} missing: {:?}", map.keys());
    }
    assert!(!map.keys().any(|k| k.starts_with("mcp__web__")));
}

#[tokio::test]
async fn call_tool_returns_server_result() {
    let map = tools().await;
    let out = map["mcp__t__echo"].invoke(json!({"text": "hi"})).await.unwrap();
    assert_eq!(out["content"][0]["text"], json!("hi"));
    // A successful result must not look like an error to the agent loop.
    assert!(!out.to_string().contains("Error"), "{}", out);
}

#[tokio::test]
async fn call_tool_is_error_becomes_tool_error() {
    let map = tools().await;
    let err = map["mcp__t__fail"].invoke(json!({})).await.unwrap_err();
    let msg = format!("{:#}", err);
    assert!(msg.contains("boom") && msg.contains("'fail'") && msg.contains("'t'"), "{}", msg);
}

#[tokio::test]
async fn read_resource_returns_server_contents() {
    let map = tools().await;
    let out = map["ReadMcpResourceTool"].invoke(json!({"server": "t", "uri": "mem://x"})).await.unwrap();
    assert_eq!(out["contents"][0]["text"], json!("hello resource"));
}
