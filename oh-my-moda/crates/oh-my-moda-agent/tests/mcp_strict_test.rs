//! Integration tests for REQ-052 / SA-052: --strict-mcp-config enforcement.
//!
//! AC-052-01: with --strict-mcp-config --mcp-config <valid_config>, only the
//!            servers in that config are usable; anything else is rejected.
//! AC-052-02: with --strict-mcp-config and no --mcp-config, no MCP server is usable.
//! AC-052-03: attempting to use a server outside --mcp-config returns an explicit error.
//! NFR-052-03: without --strict-mcp-config, standard behavior (same allow-list,
//!            non-strict error wording) is preserved.

use oh_my_moda_agent::tool::{McpTool, Tool};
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

fn settings() -> Arc<Settings> {
    Arc::new(Settings::default())
}

fn strict_tool_with_config() -> McpTool {
    let cfg = McpConfig::from_str(VALID_CONFIG).expect("valid config must parse");
    McpTool::with_config(settings(), cfg, true, false)
}

// AC-052-01: only configured servers pass the allow-list gate.
#[tokio::test]
async fn ac_052_01_only_configured_servers_are_admitted() {
    let tool = strict_tool_with_config();

    // list_servers shows exactly the configured servers, nothing else.
    let listed = tool.invoke(json!({"operation": "list_servers"})).await.unwrap();
    let names: Vec<&str> = listed["servers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["alpha", "beta"]);
    assert_eq!(listed["strict_mcp_config"], json!(true));

    // A configured server passes the allow-list gate. (Its command does not
    // exist / its url is HTTP, so the call fails later at the transport step —
    // crucially NOT with the strict-mcp-config refusal.)
    let err = tool
        .invoke(json!({"operation": "call_tool", "server_name": "alpha", "tool_name": "x"}))
        .await
        .unwrap_err();
    let msg = format!("{:#}", err);
    assert!(!msg.contains("strict-mcp-config"), "configured server must pass the gate, got: {}", msg);

    let err = tool
        .invoke(json!({"operation": "read_resource", "server_name": "beta", "resource_uri": "file:///etc/hosts"}))
        .await
        .unwrap_err();
    let msg = format!("{:#}", err);
    assert!(!msg.contains("strict-mcp-config"), "configured server must pass the gate, got: {}", msg);
}

// AC-052-02: strict mode without --mcp-config loads no servers at all.
#[tokio::test]
async fn ac_052_02_strict_without_config_loads_nothing() {
    let tool = McpTool::with_config(settings(), McpConfig::empty(), true, false);

    let listed = tool.invoke(json!({"operation": "list_servers"})).await.unwrap();
    assert_eq!(listed["servers"].as_array().unwrap().len(), 0);
    assert_eq!(listed["strict_mcp_config"], json!(true));

    for server in ["alpha", "anything", ""] {
        let err = tool
            .invoke(json!({"operation": "call_tool", "server_name": server, "tool_name": "x"}))
            .await
            .unwrap_err();
        let msg = format!("{:#}", err);
        assert!(msg.contains("strict-mcp-config"), "strict refusal expected for '{}', got: {}", server, msg);
    }
}

// AC-052-03: strict mode rejects a server that is not in --mcp-config, with an explicit error.
#[tokio::test]
async fn ac_052_03_unlisted_server_is_rejected_with_explicit_error() {
    let tool = strict_tool_with_config();

    for op in ["call_tool", "read_resource"] {
        let mut args = json!({"operation": op, "server_name": "evil-server"});
        if op == "call_tool" {
            args["tool_name"] = json!("do_thing");
        } else {
            args["resource_uri"] = json!("file:///etc/passwd");
        }
        let err = tool.invoke(args).await.unwrap_err();
        let msg = format!("{:#}", err);
        assert!(msg.contains("strict-mcp-config"), "expected strict-mcp-config error, got: {}", msg);
        assert!(msg.contains("evil-server"), "error must name the rejected server, got: {}", msg);
        assert!(msg.contains("--mcp-config"), "error must point at --mcp-config, got: {}", msg);
    }
}

// NFR-052-03: without --strict-mcp-config, behavior is the standard (non-strict) path.
#[tokio::test]
async fn nfr_052_03_non_strict_mode_keeps_standard_wording() {
    // Non-strict with a config: configured servers pass the gate.
    let cfg = McpConfig::from_str(VALID_CONFIG).unwrap();
    let tool = McpTool::with_config(settings(), cfg, false, false);
    let err = tool
        .invoke(json!({"operation": "call_tool", "server_name": "alpha", "tool_name": "x"}))
        .await
        .unwrap_err();
    let msg = format!("{:#}", err);
    assert!(!msg.contains("strict-mcp-config"), "non-strict mode must not claim strict mode: {}", msg);

    // Non-strict without --mcp-config: explicit but non-strict error.
    let tool = McpTool::with_config(settings(), McpConfig::empty(), false, false);
    let err = tool
        .invoke(json!({"operation": "call_tool", "server_name": "alpha", "tool_name": "x"}))
        .await
        .unwrap_err();
    let msg = format!("{:#}", err);
    assert!(!msg.contains("strict-mcp-config"), "non-strict mode must not claim strict mode: {}", msg);
    assert!(msg.contains("--mcp-config"), "non-strict error should point at --mcp-config: {}", msg);
}

// FR-052-01: the CLI accepts the flag (schema-level check of the tool behavior is
// covered above; CLI parsing is exercised in the manual CLI verification).
#[tokio::test]
async fn mcp_tool_exposes_expected_schema() {
    let tool = strict_tool_with_config();
    let schema = tool.input_schema();
    let ops = schema["properties"]["operation"]["enum"].as_array().unwrap().clone();
    assert!(ops.contains(&json!("list_servers")));
    assert!(ops.contains(&json!("call_tool")));
    assert!(ops.contains(&json!("read_resource")));
    assert_eq!(tool.name(), "mcp");
}
