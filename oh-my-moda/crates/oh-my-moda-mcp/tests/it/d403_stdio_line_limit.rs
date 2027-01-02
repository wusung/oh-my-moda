//! D-403：MCP stdio 伺服器的單行輸出加上大小上限（stdout 16 MiB、stderr 每行 4 KiB）。
//!
//! Fixture 伺服器會完成 `initialize` 握手，因此不會在握手階段失敗；單行上限
//! 的觸發發生在握手之後，請求 waiter 在飛行中時被 reader 任務中止。
//! 不改環境變數與目前目錄。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::json;
use std::time::{Duration, Instant};

fn timeouts() -> McpTimeouts {
    McpTimeouts {
        startup: Duration::from_secs(30),
        request: Duration::from_secs(30),
        ..McpTimeouts::default()
    }
}

fn config(command: String, args: Vec<String>) -> McpConfig {
    let cfg = json!({"mcpServers": {"t": {"command": command, "args": args}}});
    McpConfig::from_str(&cfg.to_string()).unwrap()
}

const FAKE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// 輸出一條超過 16 MiB 的單行作為 tools/call 的回應 → 讀取時就中止連線。
fn stdout_long_config() -> McpConfig {
    config(
        "python3".into(),
        vec!["-I".into(), format!("{}/d403_stdout_long.py", FAKE_DIR)],
    )
}

/// 於 initialize 時寫一條超過 4 KiB 的單行到 stderr，隨即 exit 0。
fn stderr_long_config() -> McpConfig {
    config(
        "python3".into(),
        vec!["-I".into(), format!("{}/d403_stderr_long.py", FAKE_DIR)],
    )
}

#[tokio::test]
async fn stdout_line_over_limit_aborts_connection() {
    let pool = McpClientPool::new(stdout_long_config(), timeouts());
    let client = pool.client("t").await.expect("handshake must complete");
    let err = client
        .call_tool("echo", json!({}))
        .await
        .unwrap_err();
    let msg = format!("{err:#}");
    // 連線被中止（reader 把超長線偵測為異常並 fail in-flight 請求）。
    assert!(
        msg.contains("aborted") || msg.contains("exited") || msg.contains("process exited"),
        "{msg}"
    );
    assert!(msg.contains("'t'"), "{msg}");
    // 錯誤訊息不含伺服器送來的內容（伺服器回應是大量 'x'）。
    assert!(!msg.contains(&"x".repeat(16)), "{msg}");
    // 連線已中止，不自動重啟成功：再試也失敗。
    let client = pool.client("t").await.expect("client object still obtainable");
    let err2 = client
        .call_tool("echo", json!({}))
        .await
        .unwrap_err();
    let msg2 = format!("{err2:#}");
    assert!(
        msg2.contains("aborted") || msg2.contains("exited") || msg2.contains("process exited"),
        "{msg2}"
    );
}

#[tokio::test]
async fn stdout_line_over_limit_is_reported_every_time() {
    for round in 0..20 {
        let pool = McpClientPool::new(stdout_long_config(), timeouts());
        let client = pool.client("t").await.expect("round {round} handshake");
        let err = client
            .call_tool("echo", json!({}))
            .await
            .unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("aborted") || msg.contains("exited") || msg.contains("process exited"),
            "round {round}: {msg}"
        );
    }
}

#[tokio::test]
async fn stderr_line_over_4kib_is_truncated_to_4kib() {
    for round in 0..10 {
        let pool = McpClientPool::new(stderr_long_config(), timeouts());
        let client = pool.client("t").await.expect("round {round} handshake");
        let start = Instant::now();
        // 伺服器已在 initialize 後結束，再呼叫工具會觸發 exited()，攜帶 stderr 尾巴。
        let err = client
            .call_tool("echo", json!({}))
            .await
            .unwrap_err();
        let took = start.elapsed();
        assert!(took < Duration::from_secs(10), "drain must not block: {took:?}");
        let msg = format!("{err:#}");
        assert!(msg.contains("; stderr:"), "round {round}: {msg}");
        // 只留前 4 KiB：含 4096 個 'y'，不含第 4097 個以後的連續段。
        assert!(msg.contains(&"y".repeat(4096)), "round {round}: {msg}");
        assert!(!msg.contains(&"y".repeat(4097)), "round {round}: {msg}");
    }
}

// ---------------------------------------------------------------------------
// 關閉 stdin 後子行程不結束時，收尾流程必須終止它（stub 忽略 stdin 關閉）。
// ---------------------------------------------------------------------------

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/fake_mcp_server.py");

fn pool_linger(dir: &std::path::Path) -> McpClientPool {
    let cfg = json!({"mcpServers": {"t": {
        "command": "python3",
        "args": ["-I", FAKE, "linger"],
        "env": {"FAKE_MCP_PID_FILE": dir.join("pid").to_str().unwrap()}
    }}});
    McpClientPool::new(McpConfig::from_str(&cfg.to_string()).unwrap(), timeouts())
}

fn is_alive(pid: i32) -> bool {
    // SAFETY: signal 0 only checks existence.
    unsafe { libc::kill(pid, 0) == 0 }
}

#[tokio::test]
async fn stdin_close_terminates_lingering_server() {
    let dir = tempfile::tempdir().unwrap();
    let pool = std::sync::Arc::new(pool_linger(dir.path()));
    let client = pool.client("t").await.expect("linger server must handshake");
    let pid: i32 = std::fs::read_to_string(dir.path().join("pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(is_alive(pid));
    let _ = client.call_tool("echo", serde_json::json!({"text": "x"})).await;
    pool.shutdown().await;
    let deadline = Instant::now() + Duration::from_secs(5);
    while is_alive(pid) {
        assert!(
            Instant::now() < deadline,
            "server {pid} must be terminated after shutdown"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    // 已關閉的伺服器不會被自動重新啟動。
    let client = pool.client("t").await.unwrap();
    let err = client
        .call_tool("echo", serde_json::json!({"text": "x"}))
        .await
        .unwrap_err();
    assert!(
        format!("{err:#}").contains("not running"),
        "{err:#}"
    );
}
