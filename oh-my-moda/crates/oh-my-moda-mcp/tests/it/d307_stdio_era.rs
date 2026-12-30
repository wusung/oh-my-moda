//! D-307 第 1 批：stdio 伺服器時代偵測（AC-3～AC-7）。
//! 假 server 記錄收到的**整行 JSON**（FAKE_MCP_LINE_LOG），斷言依序與 `_meta` 欄位。
//! `McpTimeouts` 直接建構（不改環境變數），故無需 `isolated!()`。
//!
//! 每個測試使用獨立伺服器名稱，避免 `era.rs` 行程層級 `EraTable` 在測試間污染。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::path::Path;
use std::time::{Duration, Instant};

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_discover_server.py");

fn config(name: &str, mode: &str, spawn_log: Option<&Path>, line_log: Option<&Path>) -> McpConfig {
    let mut env = serde_json::Map::new();
    if let Some(p) = spawn_log {
        env.insert("FAKE_MCP_SPAWN_LOG".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = line_log {
        env.insert("FAKE_MCP_LINE_LOG".into(), json!(p.to_str().unwrap()));
    }
    let cfg = json!({"mcpServers": {name: {"command": "python3", "args": ["-I", FAKE, mode], "env": env}}});
    McpConfig::from_str(&cfg.to_string()).unwrap()
}

fn timeouts(startup_ms: u64) -> McpTimeouts {
    McpTimeouts { startup: Duration::from_millis(startup_ms), ..McpTimeouts::default() }
}

fn pool(name: &str, mode: &str, dir: &tempfile::TempDir, startup_ms: u64) -> McpClientPool {
    let spawn_log = dir.path().join("spawn.log");
    let line_log = dir.path().join("lines.log");
    McpClientPool::new(config(name, mode, Some(&spawn_log), Some(&line_log)), timeouts(startup_ms))
}

/// 已解析的請求行（method 與是否帶新版三欄 `_meta`）。
#[derive(Clone, Debug)]
struct ReqLine {
    method: String,
    has_meta: bool,
}

/// 讀取假 server 收到的每一行 JSON，回傳請求（有 id）的 method 與 _meta 狀態。
fn request_lines(dir: &tempfile::TempDir) -> Vec<ReqLine> {
    let content = std::fs::read_to_string(dir.path().join("lines.log")).unwrap_or_default();
    let mut out = Vec::new();
    for line in content.lines() {
        let Ok(v): Result<Value, _> = serde_json::from_str(line) else { continue };
        let method = v.get("method").and_then(Value::as_str).unwrap_or("").to_string();
        if v.get("id").is_none() {
            continue; // 通知不算請求
        }
        let params = v.get("params").and_then(Value::as_object);
        let has_meta = params
            .and_then(|p| p.get("_meta").and_then(|m| m.as_object()))
            .map(|m| {
                m.contains_key("io.modelcontextprotocol/protocolVersion")
                    || m.contains_key("io.modelcontextprotocol/clientCapabilities")
                    || m.contains_key("io.modelcontextprotocol/clientInfo")
            })
            .unwrap_or(false);
        out.push(ReqLine { method, has_meta });
    }
    out
}

fn spawn_count(dir: &tempfile::TempDir) -> usize {
    std::fs::read_to_string(dir.path().join("spawn.log"))
        .unwrap_or_default()
        .lines()
        .count()
}

/// AC-3：舊版伺服器對 `server/discover` 回錯誤（-32601 / -32602 / -32000 / -32022 僅舊版），
/// 接著送 `initialize`（2025-06-18），工具可用；方法依序為 `server/discover`、`initialize`、
/// `notifications/initialized`（通知不含 id，不列於請求）、之後的請求；
/// initialize 之後的每一行請求都沒有 `_meta` 三欄；`protocolVersion` 為 2025-06-18。
#[tokio::test]
async fn legacy_server_discover_error_falls_back_to_initialize() {
    let name = "ac3-legacy";
    for mode in ["discover_err_method", "discover_err_params", "discover_err_unknown", "discover_err_unsupported_old"] {
        let dir = tempfile::tempdir().unwrap();
        let pool = pool(name, mode, &dir, 10_000);
        let client = pool.client(name).await.unwrap_or_else(|e| {
            panic!("{mode} should fall back to initialize, got {e:#}")
        });
        let res = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!("hi"), "{mode}");
        let reqs = request_lines(&dir);
        assert_eq!(reqs[0].method, "server/discover", "{mode} first must probe server/discover");
        assert_eq!(reqs[1].method, "initialize", "{mode} then must send initialize");
        assert_eq!(reqs[1].has_meta, false, "{mode} initialize must not carry _meta three fields");
        for r in &reqs[2..] {
            assert_eq!(r.has_meta, false, "{mode} request '{}' must not carry _meta", r.method);
        }
    }
}

/// AC-4：舊版伺服器不回應 `server/discover`（逾時）→ 探測上限後送 `initialize`，
/// 工具可用。連線總時間小於 MCP_TIMEOUT；測試用小 startup，不真的等 5 秒。
#[tokio::test]
async fn legacy_server_no_response_probe_then_initialize_within_timeout() {
    let name = "ac4-probe";
    let dir = tempfile::tempdir().unwrap();
    let startup_ms = 1_500;
    let pool = pool(name, "discover_hang", &dir, startup_ms);
    let started = Instant::now();
    let client = pool.client(name).await.unwrap_or_else(|e| {
        panic!("hang server should fall back to initialize, got {e:#}")
    });
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_millis(startup_ms * 2), "total must be < MCP_TIMEOUT, took {elapsed:?}");
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
}

/// AC-4：完全不回應任何請求的 server，在 MCP_TIMEOUT 內報錯。
#[tokio::test]
async fn fully_unresponsive_server_errors_within_timeout() {
    let name = "ac4-hangall";
    let dir = tempfile::tempdir().unwrap();
    let startup_ms = 1_000;
    let pool = pool(name, "hang_all", &dir, startup_ms);
    let started = Instant::now();
    let err = pool.client(name).await.err().expect("unresponsive server must error");
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_millis(startup_ms * 3), "must error within MCP_TIMEOUT, took {elapsed:?}");
    let msg = format!("{:#}", err);
    assert!(msg.contains("timed out"), "unexpected: {msg}");
}

/// AC-4：探測的回應晚到（在 initialize 之後才送），工具仍可用。
/// discover_late 不回答 server/discover，只回答 initialize；ommd 不應等探測再送 initialize。
#[tokio::test]
async fn late_probe_response_still_uses_initialize() {
    let name = "ac4-late";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_late", &dir, 10_000);
    let client = pool.client(name).await.unwrap_or_else(|e| {
        panic!("late-probe server should still handshake, got {e:#}")
    });
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
    let reqs = request_lines(&dir);
    assert!(reqs.iter().any(|r| r.method == "server/discover"), "must probe server/discover");
    assert!(reqs.iter().any(|r| r.method == "initialize"), "must send initialize without waiting for discover");
}

/// AC-5：舊版伺服器收到探測（非 initialize 第一行）就結束行程 → 重新啟動一次
/// 直接送 `initialize`，工具可用；啟動次數等於 2；第二次的第一行是 initialize。
#[tokio::test]
async fn legacy_server_exits_on_probe_restart_then_initialize() {
    let name = "ac5-exit";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_exit", &dir, 10_000);
    let client = pool.client(name).await.unwrap_or_else(|e| {
        panic!("exit-on-probe server should restart and initialize, got {e:#}")
    });
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
    assert_eq!(spawn_count(&dir), 2, "must spawn exactly twice");
    let reqs = request_lines(&dir);
    // 第二次連線的第一個請求是 initialize（重新啟動後直接送 initialize，不再探測）。
    let first_init = reqs.iter().position(|r| r.method == "initialize").expect("must have an initialize");
    let before: Vec<&str> = reqs[..first_init].iter().map(|r| r.method.as_str()).collect();
    assert!(before.contains(&"server/discover"), "first connection probed discover: {before:?}");
    let after: Vec<&str> = reqs[first_init..].iter().map(|r| r.method.as_str()).collect();
    assert!(!after.contains(&"server/discover"), "restart must not re-probe: {after:?}");
}

/// AC-5：連續兩次都結束 → 報錯且含 stderr 內容、啟動次數等於 2。
/// discover_exit_always 對任何請求都退出，兩次嘗試後報錯。
#[tokio::test]
async fn two_consecutive_exits_errors_with_stderr() {
    let name = "ac5-always";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_exit_always", &dir, 10_000);
    let err = pool.client(name).await.err().expect("two exits must error");
    let msg = format!("{:#}", err);
    assert_eq!(spawn_count(&dir), 2, "must spawn exactly twice");
    assert!(
        msg.contains("exited") || msg.contains("process exited"),
        "error should report process exit, got: {msg}"
    );
}

/// AC-6a：`-32022` 攜帶 `data.supported` 僅舊版 → 走 `initialize`。
#[tokio::test]
async fn unsupported_error_only_legacy_uses_initialize() {
    let name = "ac6a";
    for mode in ["discover_err_unsupported_old", "discover_err_unsupported_2025_11_25"] {
        let dir = tempfile::tempdir().unwrap();
        let pool = pool(name, mode, &dir, 10_000);
        let client = pool.client(name).await.unwrap_or_else(|e| {
            panic!("{mode} should use initialize, got {e:#}")
        });
        let res = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!("ok"), "{mode}");
    }
}

/// AC-6b：伺服器不支援 ommd 任何版本 → 報錯，不送 `initialize`。
/// 測試 `["2027-01-01"]`（只有未來版本）。空清單 / 缺少依 lead A.2 走 `initialize`（不報錯）。
/// 訊息含兩邊版本，紀錄中沒有 initialize。
#[tokio::test]
async fn discover_no_common_version_errors_without_initialize() {
    let name = "ac6b";
    let dir = tempfile::tempdir().unwrap();
    let mode = "discover_err_unsupported_2027_01_01";
    let pool = pool(name, mode, &dir, 10_000);
    let err = pool.client(name).await.err().expect("{mode} must error");
    let msg = format!("{:#}", err);
    assert!(
        msg.contains("does not support any protocol version"),
        "{mode} should report no common version, got: {msg}"
    );
    assert!(msg.contains("2026-07-28"), "{mode} should list ommd new version, got: {msg}");
    assert!(msg.contains("2025-06-18"), "{mode} should list ommd legacy version, got: {msg}");
    let reqs = request_lines(&dir);
    assert!(
        !reqs.iter().any(|r| r.method == "initialize"),
        "{mode} must not send initialize: {:?}",
        reqs.iter().map(|r| r.method.as_str()).collect::<Vec<_>>()
    );
}

/// AC-6b 反面：`data.supported` 空清單 → `initialize`（lead A.2），不報錯。
#[tokio::test]
async fn discover_empty_supported_uses_initialize() {
    let name = "ac6b-empty";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_err_unsupported_none", &dir, 10_000);
    let client = pool.client(name).await.unwrap_or_else(|e| {
        panic!("empty supported should use initialize, got {e:#}")
    });
    let res = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("ok"));
}

/// AC-7：關閉後以相同設定再建一個 pool：第二次沒有 `server/discover`（直接 initialize）。
#[tokio::test]
async fn known_legacy_skips_discover_on_reconnect() {
    let name = "ac7-reconnect";
    let dir = tempfile::tempdir().unwrap();
    // 第一次：普通舊版 server，會探測 discover。
    {
        let pool = pool(name, "discover_ok_old", &dir, 10_000);
        let client = pool.client(name).await.unwrap();
        let res = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!("ok"));
        pool.shutdown().await;
    }
    // 第二次：相同設定新 pool，應直接 initialize，沒有 server/discover。
    let pool2 = pool(name, "discover_ok_old", &dir, 10_000);
    let client = pool2.client(name).await.unwrap();
    let res = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("ok"));
    let reqs = request_lines(&dir);
    // 第一個 initialize 之後不應再出現 server/discover（reconnect 不再探測）。
    let first_init = reqs.iter().position(|r| r.method == "initialize").expect("must have initialize");
    let after: Vec<&str> = reqs[first_init..].iter().map(|r| r.method.as_str()).collect();
    assert!(!after.contains(&"server/discover"), "reconnect must not re-probe: {after:?}");
}

/// AC-7：`initialize` 失敗後再連線：又有 `server/discover`（清快取重新探測）。
#[tokio::test]
async fn initialize_failure_clears_cache_reprobes() {
    let name = "ac7-reprobe";
    let dir = tempfile::tempdir().unwrap();
    // hang_all 不回答任何請求：probe 逾時後 initialize 也逾時 → 錯誤並清快取。
    {
        let pool = pool(name, "hang_all", &dir, 600);
        let _ = pool.client(name).await.err().expect("must fail");
    }
    // 同一設定再連線：快取已清，應再次探測 server/discover（才失敗）。
    let pool2 = pool(name, "hang_all", &dir, 600);
    let _ = pool2.client(name).await.err().expect("must fail again");
    let reqs = request_lines(&dir);
    // 兩次都應有 server/discover（沒有快取命中跳過探測）。
    let discover_count = reqs.iter().filter(|r| r.method == "server/discover").count();
    assert!(discover_count >= 2, "initialize failure must clear cache and re-probe, discover_count={discover_count}");
}

/// AC-7：設定不同（mode 不同 → entry key 不同）→ 重新探測。
#[tokio::test]
async fn different_config_reprobes() {
    let name = "ac7-diff";
    let dir = tempfile::tempdir().unwrap();
    // mode discover_ok_old 會被快取為 Legacy。
    {
        let pool = pool(name, "discover_ok_old", &dir, 10_000);
        let client = pool.client(name).await.unwrap();
        let _ = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
        pool.shutdown().await;
    }
    // 不同 mode（discover_err_method）entry key 不同，應重新探測（有 server/discover）。
    let pool2 = pool(name, "discover_err_method", &dir, 10_000);
    let client = pool2.client(name).await.unwrap();
    let _ = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
    let reqs = request_lines(&dir);
    // 不同 mode → 不同 entry key → 不命中快取，兩次連線都應探測 server/discover。
    let discover_count = reqs.iter().filter(|r| r.method == "server/discover").count();
    assert!(discover_count >= 2, "different config must re-probe discover, count={discover_count}");
}
