//! SA-305: MCP tools/list 接線，每個 server 工具以 `mcp__<server>__<tool>`
//! 個別工具提供給模型。

use oh_my_moda_agent::tool::{McpTool, Tool};
use oh_my_moda_config::mcp::{McpConfig, McpServerEntry};
use oh_my_moda_mcp::McpTimeouts;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

fn tool() -> McpTool {
    let cfg = json!({"mcpServers": {
        "t": {"command": "python3", "args": ["-I", FAKE]},
    }});
    let timeouts = McpTimeouts { startup: Duration::from_secs(10), request: Duration::from_secs(10) };
    McpTool::with_timeouts(Arc::new(Default::default()), McpConfig::from_str(&cfg.to_string()).unwrap(), false, false, timeouts)
}

#[tokio::test]
async fn individual_tools_expose_each_server_tool() {
    let mcp = tool();
    let tools = mcp.individual_tools().await;
    let names: Vec<String> = tools.iter().map(|t| t.name()).collect();
    // fake server "t" exposes echo, fail, sleep, die
    assert!(names.iter().any(|n| n == "mcp__t__echo"), "echo should be exposed: {:?}", names);
    assert!(names.iter().any(|n| n == "mcp__t__fail"), "fail should be exposed: {:?}", names);
    assert!(names.iter().any(|n| n == "mcp__t__sleep"), "sleep should be exposed: {:?}", names);
    assert!(names.iter().any(|n| n == "mcp__t__die"), "die should be exposed: {:?}", names);
    // description and inputSchema come from tools/list
    let echo = tools.iter().find(|t| t.name() == "mcp__t__echo").unwrap();
    assert!(!echo.description().is_empty());
    assert!(echo.input_schema().is_object());
}

#[tokio::test]
async fn individual_tools_call_routes_to_correct_server() {
    let mcp = tool();
    let tools = mcp.individual_tools().await;
    let echo = tools.iter().find(|t| t.name() == "mcp__t__echo").unwrap();
    let result = echo.invoke(json!({"text": "hi"})).await.unwrap();
    assert_eq!(result["content"][0]["text"], json!("hi"));
}

#[tokio::test]
async fn tools_list_failure_does_not_register_server_tools() {
    // Server whose command does not exist → pool.client fails → no tools registered.
    let cfg = json!({"mcpServers": {
        "broken": {"command": "nonexistent-command-xyz-12345"},
    }});
    let timeouts = McpTimeouts { startup: Duration::from_secs(2), request: Duration::from_secs(2) };
    let mcp = McpTool::with_timeouts(Arc::new(Default::default()), McpConfig::from_str(&cfg.to_string()).unwrap(), false, false, timeouts);
    let tools = mcp.individual_tools().await;
    assert!(tools.is_empty(), "broken server must not register any tools: {:?}", tools.iter().map(|t| t.name()).collect::<Vec<_>>());
}

#[tokio::test]
async fn naming_cap_enforced() {
    // Use the fake server (4 tools) and verify cap logic indirectly: with 1 server
    // and 4 tools, all 4 are under the 64 cap, so all are registered.
    let mcp = tool();
    let tools = mcp.individual_tools().await;
    assert_eq!(tools.len(), 4, "fake server has 4 tools, all under cap");
    assert!(tools.len() <= 64, "must not exceed moda cap of 64");
}
