//! D-036: stdio MCP client against a fake server (tests/fixtures/fake_mcp_server.py).

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts, PROTOCOL_VERSION};
use serde_json::json;
use std::time::Duration;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_mcp_server.py");

fn config(mode: &str, spawn_log: Option<&std::path::Path>) -> McpConfig {
    let mut env = serde_json::Map::new();
    if let Some(p) = spawn_log {
        env.insert("FAKE_MCP_SPAWN_LOG".into(), json!(p.to_str().unwrap()));
    }
    let cfg = json!({"mcpServers": {
        "t": {"command": "python3", "args": ["-I", FAKE, mode], "env": env},
        "web": {"url": "http://127.0.0.1:9/mcp"},
        "missing": {"command": "ommd-test-no-such-mcp-command"}
    }});
    McpConfig::from_str(&cfg.to_string()).unwrap()
}

fn timeouts(startup_ms: u64, request_ms: u64) -> McpTimeouts {
    McpTimeouts { startup: Duration::from_millis(startup_ms), request: Duration::from_millis(request_ms), tool_call: Duration::from_millis(request_ms), ..McpTimeouts::default() }
}

fn pool(mode: &str) -> McpClientPool {
    McpClientPool::new(config(mode, None), timeouts(10_000, 10_000))
}

#[tokio::test]
async fn handshake_sends_protocol_version_and_client_name() {
    let pool = pool("normal");
    let client = pool.client("t").await.unwrap();
    let init = client.initialize_result();
    assert_eq!(init["protocolVersion"], json!(PROTOCOL_VERSION));
    assert_eq!(init["serverInfo"]["client"], json!("ommd"));
    let tools = client.list_tools().await.unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["echo", "fail", "sleep", "die"]);
}

#[tokio::test]
async fn tools_call_success_after_initialized_notification() {
    let pool = pool("normal");
    let client = pool.client("t").await.unwrap();
    let res = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();
    assert_eq!(res["isError"], json!(false), "server must have seen notifications/initialized: {}", res);
    assert_eq!(res["content"][0]["text"], json!("hi"));
}

#[tokio::test]
async fn tools_call_is_error_is_passed_through() {
    let pool = pool("normal");
    let res = pool.client("t").await.unwrap().call_tool("fail", json!({})).await.unwrap();
    assert_eq!(res["isError"], json!(true));
    assert_eq!(res["content"][0]["text"], json!("boom"));
}

#[tokio::test]
async fn json_rpc_error_names_server_and_method() {
    let pool = pool("normal");
    let err = pool.client("t").await.unwrap().call_tool("nope", json!({})).await.unwrap_err();
    let msg = format!("{:#}", err);
    assert!(msg.contains("'t'") && msg.contains("tools/call") && msg.contains("unknown tool"), "{}", msg);
}

#[tokio::test]
async fn resources_read_returns_contents() {
    let pool = pool("normal");
    let res = pool.client("t").await.unwrap().read_resource("mem://greeting").await.unwrap();
    assert_eq!(res["contents"][0]["uri"], json!("mem://greeting"));
    assert_eq!(res["contents"][0]["text"], json!("hello resource"));
}

#[tokio::test]
async fn request_timeout_names_server_method_and_env_var() {
    let pool = McpClientPool::new(config("normal", None), timeouts(10_000, 500));
    let client = pool.client("t").await.unwrap();
    let err = client.call_tool("sleep", json!({})).await.unwrap_err();
    let msg = format!("{:#}", err);
    assert!(msg.contains("'t'") && msg.contains("timed out") && msg.contains("tools/call"), "{}", msg);
    assert!(msg.contains("MCP_TOOL_TIMEOUT"), "{}", msg);
}

#[tokio::test]
async fn handshake_timeout_names_server_and_initialize() {
    let pool = McpClientPool::new(config("hang_init", None), timeouts(500, 10_000));
    let err = pool.client("t").await.err().expect("handshake must time out");
    let msg = format!("{:#}", err);
    assert!(msg.contains("'t'") && msg.contains("timed out") && msg.contains("initialize"), "{}", msg);
    assert!(msg.contains("MCP_TIMEOUT"), "{}", msg);
}

#[tokio::test]
async fn server_exit_is_reported_and_not_respawned() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("spawns.log");
    let pool = McpClientPool::new(config("normal", Some(&log)), timeouts(10_000, 10_000));
    let err = pool.client("t").await.unwrap().call_tool("die", json!({})).await.unwrap_err();
    let msg = format!("{:#}", err);
    assert!(msg.contains("'t'") && msg.contains("exited") && msg.contains("tools/call"), "{}", msg);
    assert!(msg.contains("fake server dying"), "stderr tail expected in error: {}", msg);

    let client = pool.client("t").await.unwrap();
    assert!(client.is_closed());
    let err = client.call_tool("echo", json!({"text": "x"})).await.unwrap_err();
    assert!(format!("{:#}", err).contains("not running"), "{:#}", err);
    let spawns = std::fs::read_to_string(&log).unwrap();
    assert_eq!(spawns.lines().count(), 1, "server must be spawned once per session");
}

#[tokio::test]
async fn same_server_is_spawned_once_and_lazily() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("spawns.log");
    let pool = McpClientPool::new(config("normal", Some(&log)), timeouts(10_000, 10_000));
    assert!(!log.exists(), "no spawn before first use");
    for _ in 0..3 {
        pool.client("t").await.unwrap().call_tool("echo", json!({"text": "x"})).await.unwrap();
    }
    assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 1);
}

/// 只有 `url` 的伺服器走 HTTP 傳輸；連線被拒時回報伺服器名稱與失敗的請求，不含網址。
#[tokio::test]
async fn url_only_server_connects_over_http_and_reports_refusal() {
    let err = format!("{:#}", pool("normal").client("web").await.err().unwrap());
    assert!(err.contains("'web'") && err.contains("'server/discover'"), "{err}");
    assert!(!err.contains("not yet supported") && !err.contains("127.0.0.1:9"), "{err}");
}

#[tokio::test]
async fn missing_command_reports_spawn_failure() {
    let err = pool("normal").client("missing").await.err().unwrap();
    let msg = format!("{:#}", err);
    assert!(msg.contains("failed to start MCP server 'missing'"), "{}", msg);
}

#[test]
fn timeouts_from_env_overrides_and_defaults() {
    let t = McpTimeouts::from_lookup(|k| match k {
        "MCP_TIMEOUT" => Some("1500".into()),
        "MCP_TOOL_TIMEOUT" => Some("bogus".into()),
        _ => None,
    });
    assert_eq!(t.startup, Duration::from_millis(1500));
    assert_eq!(t.request, McpTimeouts::default().request);
}
