//! D-036: the `mcp` tool reaches stdio MCP servers through oh-my-moda-mcp.

use oh_my_moda_agent::tool::{McpTool, Tool};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_config::settings::Settings;
use oh_my_moda_mcp::McpTimeouts;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

fn tool() -> McpTool {
    let cfg = json!({"mcpServers": {
        "t": {"command": "python3", "args": ["-I", FAKE]},
        "web": {"url": "https://mcp.example.invalid/mcp"}
    }});
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10) };
    McpTool::with_timeouts(Arc::new(Settings::default()), McpConfig::from_str(&cfg.to_string()).unwrap(), false, false, timeouts)
}

#[tokio::test]
async fn call_tool_returns_server_result() {
    let out = tool()
        .invoke(json!({"operation": "call_tool", "server_name": "t", "tool_name": "echo", "tool_args": {"text": "hi"}}))
        .await
        .unwrap();
    assert_eq!(out["content"][0]["text"], json!("hi"));
    // A successful result must not look like an error to the agent loop.
    assert!(!out.to_string().contains("Error"), "{}", out);
}

#[tokio::test]
async fn call_tool_is_error_becomes_tool_error() {
    let err = tool()
        .invoke(json!({"operation": "call_tool", "server_name": "t", "tool_name": "fail"}))
        .await
        .unwrap_err();
    let msg = format!("{:#}", err);
    assert!(msg.contains("boom") && msg.contains("'fail'") && msg.contains("'t'"), "{}", msg);
}

#[tokio::test]
async fn read_resource_returns_server_contents() {
    let out = tool()
        .invoke(json!({"operation": "read_resource", "server_name": "t", "resource_uri": "mem://x"}))
        .await
        .unwrap();
    assert_eq!(out["contents"][0]["text"], json!("hello resource"));
}

#[tokio::test]
async fn url_server_reports_http_transport_not_supported() {
    let err = tool()
        .invoke(json!({"operation": "call_tool", "server_name": "web", "tool_name": "x"}))
        .await
        .unwrap_err();
    assert!(format!("{:#}", err).contains("HTTP MCP transport not yet supported"), "{:#}", err);
}

#[tokio::test]
async fn list_servers_is_unchanged() {
    let out = tool().invoke(json!({"operation": "list_servers"})).await.unwrap();
    let names: Vec<&str> = out["servers"].as_array().unwrap().iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["t", "web"]);
    assert_eq!(out["source"], json!("--mcp-config"));
}
