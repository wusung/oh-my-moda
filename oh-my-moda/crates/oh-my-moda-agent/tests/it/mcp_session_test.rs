//! MCP tools of a session: individual tools (SA-305), stdio calls (D-036) and
//! `--strict-mcp-config` enforcement (REQ-052).

use oh_my_moda_agent::tool::{McpSession, Tool};
use oh_my_moda_agent::tool::mcp::{McpRefusals, RefusalReason};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::McpTimeouts;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use crate::tool;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

async fn session(servers: Value, strict: bool, restricted: bool) -> Arc<McpSession> {
    let config = McpConfig::from_str(&json!({"mcpServers": servers}).to_string()).unwrap();
    let timeouts = McpTimeouts { startup: Duration::from_secs(20), request: Duration::from_secs(20), ..McpTimeouts::default() };
    let session = Arc::new(McpSession::with_timeouts(Arc::default(), config, strict, restricted, 128, timeouts, McpRefusals::new()));
    session.discover().await;
    session
}

fn fake() -> Value {
    json!({"command": "python3", "args": ["-I", FAKE]})
}

fn names(session: &Arc<McpSession>) -> Vec<String> {
    session.tools().iter().map(|t| t.name()).collect()
}

fn find(session: &Arc<McpSession>, name: &str) -> Arc<dyn Tool> {
    session.tools().into_iter().find(|t| t.name() == name).unwrap_or_else(|| panic!("{name} not offered"))
}

#[tokio::test]
async fn offers_each_server_tool_in_listed_order() {
    let s = session(json!({"t": fake(), "web": {"url": "https://mcp.example.invalid/mcp"}}), false, false).await;
    assert_eq!(
        names(&s),
        ["ListMcpResourcesTool", "ReadMcpResourceTool", "mcp__t__echo", "mcp__t__fail", "mcp__t__sleep", "mcp__t__die"]
    );
    let echo = find(&s, "mcp__t__echo");
    assert_eq!(echo.description(), "", "a missing description stays empty (FR-287-03)");
    assert_eq!(echo.input_schema(), json!({"type": "object"}));
}

#[tokio::test]
async fn calls_reach_the_server_and_is_error_becomes_an_error() {
    let s = session(json!({"t": fake()}), false, false).await;
    let out = find(&s, "mcp__t__echo").invoke(json!({"text": "hi"})).await.unwrap();
    assert_eq!(out["content"][0]["text"], json!("hi"));
    // A successful result must not look like an error to the agent loop.
    assert!(!out.to_string().contains("Error"), "{out}");

    let err = format!("{:#}", find(&s, "mcp__t__fail").invoke(json!({})).await.unwrap_err());
    assert!(err.contains("boom") && err.contains("'fail'") && err.contains("'t'"), "{err}");
}

#[tokio::test]
async fn nothing_is_offered_without_a_connected_server() {
    for servers in [json!({}), json!({"broken": {"command": "nonexistent-command-xyz-12345"}})] {
        assert_eq!(names(&session(servers, true, false).await), Vec::<String>::new());
    }
}

#[tokio::test]
async fn restricted_mode_offers_only_allowed_commands() {
    let mut entry = fake();
    entry["allowedCommands"] = json!(["echo"]);
    let s = session(json!({"t": entry.clone()}), false, true).await;
    assert_eq!(names(&s), ["ListMcpResourcesTool", "ReadMcpResourceTool", "mcp__t__echo"]);
    let err = s.call_by_full_name("mcp__t__fail", json!({})).await.unwrap_err();
    assert!(format!("{err:#}").contains("restricted"), "{err:#}");
    assert_eq!(names(&session(json!({"t": entry}), false, false).await).len(), 6);
}

// AC-052-01, AC-052-03, NFR-052-03
#[tokio::test]
async fn only_configured_servers_are_admitted() {
    let read = |server: &str| json!({"server": server, "uri": "mem://x"});
    for strict in [true, false] {
        let s = session(json!({"t": fake(), "web": {"url": "http://127.0.0.1:9/mcp"}}), strict, false).await;
        let tool = find(&s, "ReadMcpResourceTool");
        assert_eq!(tool.invoke(read("t")).await.unwrap()["contents"][0]["text"], json!("hello resource"));

        // A configured server passes the gate and fails later, at the transport.
        let err = format!("{:#}", tool.invoke(read("web")).await.unwrap_err());
        assert!(err.contains("'web'") && !err.contains("strict-mcp-config") && !err.contains("not yet supported"), "{err}");

        for name in ["ReadMcpResourceTool", "ListMcpResourcesTool"] {
            let err = format!("{:#}", find(&s, name).invoke(read("evil-server")).await.unwrap_err());
            assert!(err.contains("evil-server") && err.contains("--mcp-config"), "{err}");
            assert_eq!(err.contains("strict-mcp-config"), strict, "{err}");
        }
    }
    }

    // D-080：check_server 依拒絕原因給出不同的 tool_result 訊息。
    fn read_resource(server: &str) -> Value {
        json!({"server": server, "uri": "mem://x"})
    }

    async fn session_with_refusals(
        servers: Value,
        refusals: McpRefusals,
        strict: bool,
        restricted: bool,
    ) -> Arc<McpSession> {
        let config =
            McpConfig::from_str(&json!({"mcpServers": servers}).to_string()).unwrap();
        let timeouts = McpTimeouts {
            startup: Duration::from_secs(20),
            request: Duration::from_secs(20),
            ..McpTimeouts::default()
        };
        let session = Arc::new(McpSession::with_timeouts(
            Arc::default(),
            config,
            strict,
            restricted,
            128,
            timeouts,
            refusals,
        ));
        session.discover().await;
        session
    }

    #[tokio::test]
    async fn check_server_distinguishes_refusal_reasons() {
        let mut refusals = McpRefusals::new();
        refusals.insert("denied-srv".to_string(), RefusalReason::Denied);
        refusals.insert("off-srv".to_string(), RefusalReason::Disabled);
        refusals.insert("pend-srv".to_string(), RefusalReason::Unapproved);
        let s = session_with_refusals(json!({"real": fake()}), refusals, false, false).await;
        let tool = find(&s, "ReadMcpResourceTool");

        // 被政策拒絕。
        let err = format!("{:#}", tool.invoke(read_resource("denied-srv")).await.unwrap_err());
        assert!(err.contains("blocked by policy") && err.contains("deniedMcpServers"), "{err}");

        // 被停用。
        let err = format!("{:#}", tool.invoke(read_resource("off-srv")).await.unwrap_err());
        assert!(err.contains("disabled") && err.contains("disabledMcpjsonServers"), "{err}");

        // 未核准。
        let err = format!("{:#}", tool.invoke(read_resource("pend-srv")).await.unwrap_err());
        assert!(
            err.contains("not approved") && err.contains("/mcp") && err.contains("enabledMcpjsonServers"),
            "{err}"
        );

        // 真的未設定：保留 --mcp-config 提示，不泄漏其他原因。
        let err = format!(
            "{:#}",
            tool.invoke(read_resource("never-heard-of")).await.unwrap_err()
        );
        assert!(err.contains("not configured") && err.contains("--mcp-config"), "{err}");
        assert!(
            !err.contains("blocked by policy") && !err.contains("disabled") && !err.contains("not approved"),
            "{err}"
        );
    }
