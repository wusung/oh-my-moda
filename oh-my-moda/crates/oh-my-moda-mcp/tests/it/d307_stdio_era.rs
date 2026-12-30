//! D-307 第 1 批：stdio 伺服器時代偵測（AC-3～AC-7）。
//! 假 server 記錄收到的**整行 JSON**（FAKE_MCP_LINE_LOG）與 stderr（FAKE_MCP_STDERR_LOG），
//! 斷言依序、_meta 欄位、protocolVersion 與 stderr 內容。
//! `McpTimeouts` 直接建構（不改環境變數），故無需 `isolated!()`。
//!
//! 每個測試使用獨立伺服器名稱，避免 `era.rs` 行程層級 `EraTable` 在測試間污染。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::{json, Value};
use std::path::Path;
use std::time::{Duration, Instant};

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_discover_server.py");

fn config(
    name: &str,
    mode: &str,
    spawn_log: Option<&Path>,
    line_log: Option<&Path>,
    stderr_log: Option<&Path>,
    pid_log: Option<&Path>,
    count_log: Option<&Path>,
) -> McpConfig {
    let mut env = serde_json::Map::new();
    if let Some(p) = spawn_log {
        env.insert("FAKE_MCP_SPAWN_LOG".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = line_log {
        env.insert("FAKE_MCP_LINE_LOG".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = stderr_log {
        env.insert("FAKE_MCP_STDERR_LOG".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = pid_log {
        env.insert("FAKE_MCP_PID_FILE".into(), json!(p.to_str().unwrap()));
    }
    if let Some(p) = count_log {
        env.insert("FAKE_MCP_SPAWN_COUNT_FILE".into(), json!(p.to_str().unwrap()));
    }
    let cfg = json!({"mcpServers": {name: {"command": "python3", "args": ["-I", FAKE, mode], "env": env}}});
    McpConfig::from_str(&cfg.to_string()).unwrap()
}

fn timeouts(startup_ms: u64) -> McpTimeouts {
    McpTimeouts { startup: Duration::from_millis(startup_ms), ..McpTimeouts::default() }
}

fn pool(
    name: &str,
    mode: &str,
    dir: &tempfile::TempDir,
    startup_ms: u64,
    stderr: bool,
    count: bool,
) -> McpClientPool {
    let spawn_log = dir.path().join("spawn.log");
    let line_log = dir.path().join("lines.log");
    let stderr_log = if stderr { Some(dir.path().join("stderr.log")) } else { None };
    let pid_log = Some(dir.path().join("pid.log"));
    let count_log = if count { Some(dir.path().join("count.log")) } else { None };
    McpClientPool::new(config(name, mode, Some(&spawn_log), Some(&line_log), stderr_log.as_deref(), pid_log.as_deref(), count_log.as_deref()), timeouts(startup_ms))
}

/// 已解析的請求行（method 與是否帶新版三欄 `_meta`）。
#[derive(Clone, Debug)]
struct ReqLine {
    method: String,
    has_meta: bool,
    protocol_version: Option<String>,
}

/// 讀取假 server 收到的每一行 JSON，回傳請求（有 id）的 method、_meta 狀態與 protocolVersion。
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
        let protocol_version = params.and_then(|p| p.get("protocolVersion").and_then(Value::as_str)).map(|s| s.to_string());
        out.push(ReqLine { method, has_meta, protocol_version });
    }
    out
}

/// 讀取假 server 收到的所有原始方法（含通知），用於檢查 notifications/initialized。
fn all_methods(dir: &tempfile::TempDir) -> Vec<String> {
    let content = std::fs::read_to_string(dir.path().join("lines.log")).unwrap_or_default();
    let mut methods = Vec::new();
    for line in content.lines() {
        let Ok(v): Result<Value, _> = serde_json::from_str(line) else { continue };
        if let Some(m) = v.get("method").and_then(Value::as_str) {
            methods.push(m.to_string());
        }
    }
    methods
}

/// 讀取 stderr 內容。
fn stderr_text(dir: &tempfile::TempDir) -> String {
    std::fs::read_to_string(dir.path().join("stderr.log")).unwrap_or_default()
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
/// initialize 之後的每一行請求都沒有 `_meta` 三欄；`initialize` 的 protocolVersion 為 2025-06-18。
#[tokio::test]
async fn legacy_server_discover_error_falls_back_to_initialize() {
    let name = "ac3-legacy";
    for mode in ["discover_err_method", "discover_err_params", "discover_err_unknown", "discover_err_unsupported_old"] {
        let dir = tempfile::tempdir().unwrap();
        let pool = pool(name, mode, &dir, 10_000, false, false);
        let client = pool.client(name).await.unwrap_or_else(|e| {
            panic!("{mode} should fall back to initialize, got {e:#}")
        });
        let res = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!("hi"), "{mode}");
        let reqs = request_lines(&dir);
        assert_eq!(reqs[0].method, "server/discover", "{mode} first must probe server/discover");
        assert_eq!(reqs[1].method, "initialize", "{mode} then must send initialize");
        assert_eq!(reqs[1].has_meta, false, "{mode} initialize must not carry _meta three fields");
        assert_eq!(
            reqs[1].protocol_version.as_deref(),
            Some("2025-06-18"),
            "{mode} initialize protocolVersion must be 2025-06-18"
        );
        for r in &reqs[2..] {
            assert_eq!(r.has_meta, false, "{mode} request '{}' must not carry _meta", r.method);
        }
        // 完整方法順序（含通知）：server/discover、initialize、notifications/initialized、之後的請求。
        let methods = all_methods(&dir);
        assert_eq!(
            &methods[..3],
            ["server/discover", "initialize", "notifications/initialized"],
            "{mode} first three methods must be discover, initialize, notifications/initialized, got {:?}",
            &methods[..3]
        );
    }
}

/// AC-4：舊版伺服器不回應 `server/discover`（逾時）→ 探測上限後送 `initialize`，
/// 工具可用。連線總時間小於 MCP_TIMEOUT；測試用小 startup，不真的等 5 秒。
#[tokio::test]
async fn legacy_server_no_response_probe_then_initialize_within_timeout() {
    let name = "ac4-probe";
    let dir = tempfile::tempdir().unwrap();
    let startup_ms = 4_000;
    let pool = pool(name, "discover_hang", &dir, startup_ms, false, false);
    let started = Instant::now();
    let client = pool.client(name).await.unwrap_or_else(|e| {
        panic!("hang server should fall back to initialize, got {e:#}")
    });
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_millis(startup_ms), "total must be < MCP_TIMEOUT={startup_ms}ms, took {elapsed:?}");
    let reqs = request_lines(&dir);
    assert_eq!(reqs[0].method, "server/discover", "must probe server/discover first");
    assert_eq!(reqs[1].method, "initialize", "then must send initialize");
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
}

/// AC-4：完全不回應任何請求的 server，在 MCP_TIMEOUT 內報錯。
#[tokio::test]
async fn fully_unresponsive_server_errors_within_timeout() {
    let name = "ac4-hangall";
    let dir = tempfile::tempdir().unwrap();
    let startup_ms = 1_000;
    let pool = pool(name, "hang_all", &dir, startup_ms, false, false);
    let started = Instant::now();
    let err = pool.client(name).await.err().expect("unresponsive server must error");
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_millis(startup_ms * 2), "must error within 2*MCP_TIMEOUT, took {elapsed:?}");
    let msg = format!("{:#}", err);
    assert!(msg.contains("timed out"), "unexpected: {msg}");
}

/// AC-4：探測的回應晚到（在 initialize 之後才送），工具仍可用。
/// discover_late 記住探測的 id；收到 initialize 時先回 initialize，再送出探測的回應。
#[tokio::test]
async fn late_probe_response_still_uses_initialize() {
    let name = "ac4-late";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_late", &dir, 10_000, true, false);
    let client = pool.client(name).await.unwrap_or_else(|e| {
        panic!("late-probe server should still handshake, got {e:#}")
    });
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
    let reqs = request_lines(&dir);
    assert!(reqs.iter().any(|r| r.method == "server/discover"), "must probe server/discover");
    assert!(reqs.iter().any(|r| r.method == "initialize"), "must send initialize without waiting for discover");
    // initialize 必須在 server/discover 回應之前（先送 initialize，探測回應晚到）。
    let discover_idx = reqs.iter().position(|r| r.method == "server/discover").expect("must probe");
    let init_idx = reqs.iter().position(|r| r.method == "initialize").expect("must initialize");
    assert!(init_idx < discover_idx + 2, "initialize must not wait for late discover response");
    // 假 server 必須在收到 initialize 後立即送出探測的晚到回應。
    assert!(
        stderr_text(&dir).contains("discover_late answered"),
        "late probe response must be sent after initialize, stderr={:?}",
        stderr_text(&dir)
    );
}

/// AC-5：舊版伺服器收到探測（非 initialize 第一行）就結束行程 → 重新啟動一次
/// 直接送 `initialize`，工具可用；啟動次數等於 2；第二次的第一行是 initialize。
#[tokio::test]
async fn legacy_server_exits_on_probe_restart_then_initialize() {
    let name = "ac5-exit";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_exit", &dir, 10_000, false, false);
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
/// discover_exit_with_stderr 對任何請求都退出，並在結束前寫固定 stderr。
#[tokio::test]
async fn two_consecutive_exits_errors_with_stderr() {
    let name = "ac5-always";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_exit_with_stderr", &dir, 10_000, true, false);
    let err = pool.client(name).await.err().expect("two exits must error");
    let msg = format!("{:#}", err);
    assert_eq!(spawn_count(&dir), 2, "must spawn exactly twice");
    assert!(
        msg.contains("exited") || msg.contains("process exited"),
        "error should report process exit, got: {msg}"
    );
    assert!(
        msg.contains("fixed stderr message"),
        "error should contain server stderr message, got: {msg}"
    );
}

/// AC-6a：`-32022` 攜帶 `data.supported` 僅舊版 → 走 `initialize`。
#[tokio::test]
async fn unsupported_error_only_legacy_uses_initialize() {
    let name = "ac6a";
    for mode in ["discover_err_unsupported_old", "discover_err_unsupported_2025_11_25"] {
        let dir = tempfile::tempdir().unwrap();
        let pool = pool(name, mode, &dir, 10_000, false, false);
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
    let pool = pool(name, mode, &dir, 10_000, false, false);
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
    let pool = pool(name, "discover_err_unsupported_none", &dir, 10_000, false, false);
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
        let pool = pool(name, "discover_ok_old", &dir, 10_000, false, false);
        let client = pool.client(name).await.unwrap();
        let res = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
        assert_eq!(res["content"][0]["text"], json!("ok"));
        pool.shutdown().await;
    }
    // 第二次：相同設定新 pool，應直接 initialize，沒有 server/discover。
    let pool2 = pool(name, "discover_ok_old", &dir, 10_000, false, false);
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
/// 假 server hang_init_by_spawn：第 1 次正常（留下紀錄）、第 2 次不回 initialize、第 3 次正常。
/// 設定完全相同。斷言第 2 次沒有 `server/discover`、第 3 次有。
#[tokio::test]
async fn initialize_failure_clears_cache_reprobes() {
    let name = "ac7-reprobe";
    let dir = tempfile::tempdir().unwrap();
    // 每次連線後記錄目前累積的請求數，做為分段點。
    let mut cuts: Vec<usize> = Vec::new();
    // 第 1 次：正常，會探測 discover 並留下 Legacy 紀錄。
    {
        let pool = pool(name, "hang_init_by_spawn", &dir, 10_000, false, true);
        let client = pool.client(name).await.unwrap();
        let _ = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
        pool.shutdown().await;
        cuts.push(request_lines(&dir).len());
    }
    // 第 2 次：同一設定，但伺服器不回 initialize → initialize 失敗，清快取。（startup 1000 避免白等 10 秒）
    {
        let pool = pool(name, "hang_init_by_spawn", &dir, 1_000, false, true);
        let err = pool.client(name).await.err().expect("second connection must fail");
        let _ = err;
        cuts.push(request_lines(&dir).len());
    }
    // 第 3 次：同一設定，快取已清，應再次探測 server/discover（然後正常握手，因為 count==3 會回答 initialize）。
    {
        let pool = pool(name, "hang_init_by_spawn", &dir, 10_000, false, true);
        let client = pool.client(name).await.unwrap();
        let _ = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
        pool.shutdown().await;
        cuts.push(request_lines(&dir).len());
    }
    let reqs = request_lines(&dir);
    let segs: Vec<Vec<&str>> = reqs
        .iter()
        .enumerate()
        .fold(vec![Vec::new(); 3], |mut segs, (i, r)| {
            let s = cuts.iter().position(|c| i < *c).unwrap_or(2);
            segs[s].push(r.method.as_str());
            segs
        });
    // 第 1 段含 server/discover；第 2 段恰好只含 initialize；第 3 段第一個是 server/discover。
    assert!(
        segs[0].iter().any(|m| *m == "server/discover"),
        "1st connection must probe discover, seg0={:?}",
        segs[0]
    );
    assert_eq!(
        segs[1],
        vec!["initialize"],
        "2nd connection (cached legacy) must not re-probe, seg1={:?}",
        segs[1]
    );
    assert_eq!(
        segs[2].first().copied(),
        Some("server/discover"),
        "3rd connection after cache clear must probe discover again, seg2={:?}",
        segs[2]
    );
}

/// AC-7：設定不同（mode 不同 → entry key 不同）→ 重新探測。
#[tokio::test]
async fn different_config_reprobes() {
    let name = "ac7-diff";
    let dir = tempfile::tempdir().unwrap();
    // mode discover_ok_old 會被快取為 Legacy。
    {
        let pool = pool(name, "discover_ok_old", &dir, 10_000, false, false);
        let client = pool.client(name).await.unwrap();
        let _ = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
        pool.shutdown().await;
    }
    // 不同 mode（discover_err_method）entry key 不同，應重新探測（有 server/discover）。
    let pool2 = pool(name, "discover_err_method", &dir, 10_000, false, false);
    let client = pool2.client(name).await.unwrap();
    let _ = client.call_tool("echo", json!({"text": "ok"})).await.unwrap();
    let reqs = request_lines(&dir);
    // 不同 mode → 不同 entry key → 不命中快取，兩次連線都應探測 server/discover。
    let discover_count = reqs.iter().filter(|r| r.method == "server/discover").count();
    assert!(discover_count >= 2, "different config must re-probe discover, count={discover_count}");
}

/// A.4 慢啟動：假 server 啟動後先等 1 秒才開始讀，第一行不是 `initialize` 就結束。
/// `startup` 用 1600（探測上限 800），第一個連線會在 `initialize` 送出後結束。
/// 重新啟動的那次不等待。斷言成功且啟動次數為 2。
#[tokio::test]
async fn slow_start_restart_once() {
    let name = "ac4-slow";
    let dir = tempfile::tempdir().unwrap();
    let startup_ms = 1_600;
    let pool = pool(name, "discover_slow_start", &dir, startup_ms, false, true);
    let started = Instant::now();
    let client = pool.client(name).await.unwrap_or_else(|e| {
        panic!("slow-start server should restart and initialize, got {e:#}")
    });
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_millis(startup_ms), "total must be < MCP_TIMEOUT={startup_ms}ms, took {elapsed:?}");
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
    assert_eq!(spawn_count(&dir), 2, "slow start must spawn exactly twice");
}

/// 殘留行程：AC-5 兩項與 pool 關閉後，假 server pid 都不存在。
/// 改讀 /proc/<pid>/stat：檔案不存在或狀態為 Z 才算結束。
#[cfg(target_os = "linux")]
#[tokio::test]
async fn no_lingering_processes() {
    let name = "ac5-nolinger";
    let dir = tempfile::tempdir().unwrap();
    fn pid_alive(pid: &str) -> bool {
        match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(content) => content.split_whitespace().nth(2) != Some("Z"),
            Err(_) => false,
        }
    }
    // 對照：shutdown 之前，目前連線的 pid（最後一個）要存在；第一個已在重新啟動時結束。
    {
        let pool = pool(name, "discover_exit", &dir, 10_000, true, false);
        let client = pool.client(name).await.unwrap();
        let _ = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
        let pid_content = std::fs::read_to_string(dir.path().join("pid.log")).unwrap_or_default();
        let pids: Vec<&str> = pid_content.lines().collect();
        assert_eq!(pids.len(), 2, "discover_exit should spawn exactly twice, pids={pids:?}");
        assert!(
            pid_alive(pids[1]),
            "current connection pid should be alive before shutdown, pids={pids:?}"
        );
        pool.shutdown().await;
    }
    // AC-5：discover_exit 兩次結束後 pid 應不存在（2 個 pid）。
    {
        let pid_content = std::fs::read_to_string(dir.path().join("pid.log")).unwrap_or_default();
        let pids: Vec<&str> = pid_content.lines().collect();
        assert_eq!(pids.len(), 2, "discover_exit should spawn exactly twice, pids={pids:?}");
        for pid in &pids {
            assert!(!pid_alive(pid), "pid {pid} should not be alive after pool shutdown");
        }
    }
    // AC-5：discover_exit_with_stderr 連線失敗後，pid 要有 2 個且都不存在。
    {
        let pool = pool(name, "discover_exit_with_stderr", &dir, 10_000, true, false);
        let err = pool.client(name).await.err().expect("two exits must error");
        let _ = err;
        let pid_content = std::fs::read_to_string(dir.path().join("pid.log")).unwrap_or_default();
        let pids: Vec<&str> = pid_content.lines().collect();
        assert_eq!(pids.len(), 4, "discover_exit_with_stderr should spawn 4 total, pids={pids:?}");
        // 最後兩個（這次連線的）都不應存活。
        for pid in pids.iter().skip(2) {
            assert!(!pid_alive(pid), "pid {pid} should not be alive after failed connection");
        }
    }
}

/// AC-1（新版 server）：stub 對 `server/discover` 回 `DiscoverResult`，`supportedVersions` 含
/// `2026-07-28`。預期：第一行是 `server/discover`；全程沒有 `initialize` 與
/// `notifications/initialized`；`tools/list`、`tools/call` 成功。
/// AC-1（新版 server）：stub 對 `server/discover` 回 `DiscoverResult`，
/// `supportedVersions` 含 `2026-07-28`。預期：第一行是 `server/discover`；
/// 全程沒有 `initialize` 與 `notifications/initialized`；`tools/list`、`tools/call`
/// 成功；用戶端取得的 `instructions` 正確；行程只啟動一次。
#[tokio::test]
async fn ac1_new_server_discover_first_no_initialize() {
    let name = "ac1-new";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_ok_new", &dir, 10_000, false, false);
    let client = pool.client(name).await.unwrap();
    let tools = client.list_tools().await.unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["echo"]);
    let res = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("hi"));
    assert_eq!(client.instructions(), Some("INSTRUCTIONS-D307"));
    let methods = all_methods(&dir);
    assert_eq!(
        &methods[..2],
        ["server/discover", "tools/list"],
        "first must probe server/discover, then tools/list, got {:?}",
        &methods[..2]
    );
    assert!(!methods.iter().any(|m| m == "initialize"), "no initialize");
    assert!(
        !methods.iter().any(|m| m == "notifications/initialized"),
        "no notifications/initialized"
    );
    assert_eq!(spawn_count(&dir), 1, "new server must spawn exactly once");
}

/// AC-2（每個請求的 `_meta`）：假 server 對沒有 `params._meta` 三欄的請求
///（`server/discover` 除外）回 `-32602`，否則照常。
#[tokio::test]
async fn ac2_meta_every_request() {
    let name = "ac2-meta";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_no_meta", &dir, 10_000, false, false);
    let client = pool.client(name).await.unwrap();
    let tools = client.list_tools().await.unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["echo"]);
    let res = client.call_tool("echo", json!({"text": "hi"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("hi"));
    let reqs = request_lines(&dir);
    for r in &reqs {
        if r.method != "server/discover" {
            assert!(r.has_meta, "non-discover request must carry _meta, got {:?}", r.method);
        }
    }
}

/// AC-8（`resultType: "input_required"`）：該次呼叫回錯誤，訊息含 server 名稱；
/// 不當成成功，也不重試；連線仍可用於下一次呼叫（`list_tools()` 成功）。
#[tokio::test]
async fn ac8_input_required_errors_and_connection_still_usable() {
    let name = "ac8-input";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_new_input_required", &dir, 10_000, false, false);
    let client = pool.client(name).await.unwrap();
    let expected = "MCP server 'ac8-input' requires additional input to complete 'tools/call', which ommd does not support yet";
    let err = client.call_tool("echo", json!({"text": "x"})).await.err().expect("must error");
    let msg = format!("{:#}", err);
    assert_eq!(msg, expected, "unexpected: {msg}");
    let _ = client.list_tools().await.unwrap();
    let err2 = client.call_tool("echo", json!({"text": "y"})).await.err().expect("must error again");
    let msg2 = format!("{:#}", err2);
    assert_eq!(msg2, expected, "unexpected: {msg2}");
    // 假 server 紀錄：每次呼叫只送出一次 tools/call，共兩次。
    let reqs = request_lines(&dir);
    assert_eq!(
        reqs.iter().filter(|r| r.method == "tools/call").count(),
        2,
        "tools/call must be sent once per call, got {:?}",
        reqs.iter().filter(|r| r.method == "tools/call").collect::<Vec<_>>()
    );
}


/// 啟動慢的新版伺服器：啟動後睡 2.5 秒到超過探測上限才開始讀，對 `initialize` 回 `-32601`。
/// `startup` 用 4000ms（探測上限 2 秒）。預期：連線成功、工具可用、啟動次數為 1、
/// 方法順序為 `server/discover`、`initialize`、`server/discover`。
#[tokio::test]
async fn ac1_modern_slow_start() {
    let name = "ac1-slow-new";
    let dir = tempfile::tempdir().unwrap();
    let startup_ms = 4_000;
    let pool = pool(name, "discover_slow_new", &dir, startup_ms, false, true);
    let started = std::time::Instant::now();
    let client = pool.client(name).await.unwrap_or_else(|e| {
        panic!("slow-start new server should connect, got {e:#}")
    });
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_millis(startup_ms), "total must be < MCP_TIMEOUT={startup_ms}ms, took {elapsed:?}");
    let tools = client.list_tools().await.unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["echo"]);
    let res = client.call_tool("echo", json!({"text": "x"})).await.unwrap();
    assert_eq!(res["content"][0]["text"], json!("x"));
    assert_eq!(spawn_count(&dir), 1, "slow-start new server must spawn exactly once");
    let methods = all_methods(&dir);
    let seq: Vec<&str> = methods.iter().map(|m| m.as_str()).collect();
    assert!(seq.starts_with(&["server/discover", "initialize", "server/discover"]),
        "method order must be discover, initialize, discover, got {seq:?}");
}

/// 快取為 `Modern`：第二次啟動時間超過探測上限、小於 `MCP_TIMEOUT` → 成功，
/// 而且沒有送 `initialize`。假 server 第 2 次啟動才睡 2.5 秒，驗證不套用較短的探測上限。
#[tokio::test]
async fn ac1_modern_cached_uses_full_startup_time() {
    let name = "ac1-cached";
    let dir = tempfile::tempdir().unwrap();
    // 第一次：普通新版 server，會探測 discover 並快取 Modern。
    {
        let pool = pool(name, "discover_slow_new_second", &dir, 4000, false, true);
        let client = pool.client(name).await.unwrap();
        let _ = client.list_tools().await.unwrap();
        pool.shutdown().await;
    }
    // 第二次：同一設定，快取為 Modern，探測用全部剩餘時間；啟動時間 > 探測上限但 < MCP_TIMEOUT 也成功，
    // 且不送 `initialize`。
    let pool2 = pool(name, "discover_slow_new_second", &dir, 4000, false, true);
    let client = pool2.client(name).await.unwrap();
    let _ = client.list_tools().await.unwrap();
    let methods = all_methods(&dir);
    // 全程（兩次連線）的方法順序，過濾掉 notifications/ 開頭的項目。
    let filtered: Vec<&str> = methods
        .iter()
        .map(|m| m.as_str())
        .filter(|m| !m.starts_with("notifications/"))
        .collect();
    assert_eq!(
        filtered,
        ["server/discover", "tools/list", "server/discover", "tools/list"],
        "cached modern must not send initialize or re-probe, got {filtered:?}",
    );
}

/// AC-1：`-32022` 但 `data.supported` 含 `2026-07-28` → 視為 Modern，連線成功、不送 `initialize`。
#[tokio::test]
async fn ac1_unsupported_error_listing_new_version_is_modern() {
    let name = "ac1-unsupported-new";
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(name, "discover_err_unsupported_new", &dir, 10_000, false, false);
    let client = pool.client(name).await.unwrap();
    let tools = client.list_tools().await.unwrap();
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["echo"]);
    assert!(client.instructions().is_none(), "modern server instructions should be None");
    // 全程不得送 initialize。
    let methods = all_methods(&dir);
    assert!(
        !methods.iter().any(|m| m == "initialize"),
        "must not send initialize for unsupported-but-listing-new-version server, got {:?}",
        methods
    );
}