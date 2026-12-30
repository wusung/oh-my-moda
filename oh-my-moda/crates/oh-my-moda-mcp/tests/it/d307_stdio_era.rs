//! D-307 第 1 批：stdio 伺服器時代偵測（AC-3～AC-7）。
//! 每個測試啟動 `tests/fixtures/fake_discover_server.py` 子行程，驗證握手行為。
//! `McpTimeouts` 直接建構（不改環境變數），故無需 `isolated!()`。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::json;
use std::path::Path;
use std::time::Duration;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_discover_server.py");

fn config(mode: &str, spawn_log: Option<&Path>, method_log: Option<&Path>) -> McpConfig {
    let mut env = serde_json::Map::new();
    if let Some(p) = spawn_log {
        env.insert("FAKE_MCP_SPAWN_LOG".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = method_log {
        env.insert("FAKE_MCP_METHOD_LOG".into(), json!(p.to_str().unwrap()));
    }
    let cfg = json!({"mcpServers": {"t": {"command": "python3", "args": ["-I", FAKE, mode], "env": env}}});
    McpConfig::from_str(&cfg.to_string()).unwrap()
}

fn timeouts(startup_ms: u64) -> McpTimeouts {
    McpTimeouts { startup: Duration::from_millis(startup_ms), ..McpTimeouts::default() }
}

fn pool(mode: &str, dir: &tempfile::TempDir, startup_ms: u64) -> McpClientPool {
    let spawn_log = dir.path().join("spawn.log");
    let method_log = dir.path().join("methods.log");
    McpClientPool::new(config(mode, Some(&spawn_log), Some(&method_log)), timeouts(startup_ms))
}

fn methods(dir: &tempfile::TempDir) -> Vec<String> {
    std::fs::read_to_string(dir.path().join("methods.log"))
        .unwrap_or_default()
        .lines()
        .map(|s| s.to_string())
        .collect()
}

/// AC-3：舊版伺服器對 `server/discover` 回錯誤（-32601 / -32602 / -32022 僅舊版），
/// 接著送 `initialize`（2025-06-18），工具可用；第一行是 `server/discover`，隨後是 `initialize`。
#[tokio::test]
async fn legacy_server_discover_error_falls_back_to_initialize() {
    for mode in ["discover_err_method", "discover_err_params", "discover_err_unsupported_old"] {
        let dir = tempfile::tempdir().unwrap();
        let pool = pool(mode, &dir, 10_000);
        let client = pool.client("t").await.unwrap_or_else(|e| {
            panic!("{mode} should fall back to initialize, got {e:#}")
        });
        let res = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!("hi"), "{mode}");
        let msgs = methods(&dir);
        assert_eq!(msgs.first().map(|s| s.as_str()), Some("server/discover"), "{mode} must probe server/discover first");
        assert!(msgs.iter().any(|m| m == "initialize"), "{mode} must then send initialize");
    }
}

/// AC-4：舊版伺服器不回應 `server/discover`（逾時）→ 探測上限後送 `initialize`，
/// 工具可用。測試用小 startup，不真的等 5 秒。
#[tokio::test]
async fn legacy_server_no_response_probe_then_initialize() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("discover_hang", &dir, 800);
    let client = pool.client("t").await.unwrap_or_else(|e| {
        panic!("hang server should fall back to initialize, got {e:#}")
    });
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
}

/// AC-5：舊版伺服器收到探測（非 `initialize` 第一行）就結束行程 → 重新啟動一次
/// 直接送 `initialize`，工具可用。
#[tokio::test]
async fn legacy_server_exits_on_probe_restart_then_initialize() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("discover_exit", &dir, 10_000);
    let client = pool.client("t").await.unwrap_or_else(|e| {
        panic!("exit-on-probe server should restart and initialize, got {e:#}")
    });
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
}

/// AC-6a：`server/discover` 成功但只支援舊版（`supportedVersions` 含 2025-06-18），
/// → 走 `initialize`。
#[tokio::test]
async fn discover_supported_only_legacy_uses_initialize() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("discover_ok_old", &dir, 10_000);
    let client = pool.client("t").await.unwrap();
    let res = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("ok"));
}

/// AC-6b：伺服器不支援 ommd 任何版本（`-32022` 攜帶 `supportedVersions: []`）→ 報錯，
/// 不送 `initialize`。
#[tokio::test]
async fn discover_no_common_version_errors_without_initialize() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("discover_err_unsupported_none", &dir, 10_000);
    let err = pool.client("t").await.err().expect("should report no common version");
    let msg = format!("{:#}", err);
    assert!(
        msg.contains("does not support any protocol version"),
        "should report no common version, got: {msg}"
    );
}

/// 新版伺服器（第 1 批）：`server/discover` 回 `supportedVersions` 含 `2026-07-28`，
/// 第 1 批先沿用 `initialize`，不得報錯，工具可用。
#[tokio::test]
async fn modern_server_batch1_uses_initialize_without_error() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool("discover_ok_new", &dir, 10_000);
    let client = pool.client("t").await.unwrap_or_else(|e| {
        panic!("modern server should not error in batch 1, got {e:#}")
    });
    let res = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("ok"));
}
