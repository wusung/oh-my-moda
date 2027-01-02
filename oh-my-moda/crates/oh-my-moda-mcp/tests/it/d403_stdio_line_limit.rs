//! D-403：MCP stdio 伺服器的單行輸出加上大小上限（stdout 16 MiB、stderr 每行 4 KiB）。
//!
//! 用 `python3 -I -c` 內聯伺服器，不改環境變數與目前目錄。

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::json;
use std::time::{Duration, Instant};

const LONG: usize = 16 * 1024 * 1024 + 1; // 16 MiB + 1 位元組

fn timeouts() -> McpTimeouts {
    McpTimeouts {
        startup: Duration::from_secs(30),
        request: Duration::from_secs(30),
        ..McpTimeouts::default()
    }
}

fn config(servers: serde_json::Value) -> McpConfig {
    let cfg = json!({"mcpServers": servers});
    McpConfig::from_str(&cfg.to_string()).unwrap()
}

/// 輸出一條超過 16 MiB 的單行（不含換行）到 stdout，然後結束；不讀 stdin。
fn over_limit_server() -> McpConfig {
    let script = format!(
        "import sys,os; sys.stdout.buffer.write(b'x' * {}); sys.stdout.buffer.flush(); os._exit(0)",
        LONG
    );
    config(json!({"t": {"command": "python3", "args": ["-I", "-c", &script]}}))
}

/// 輸出一條超過 4 KiB 的單行到 stderr，隨即 exit 1；不寫 stdout。
fn over_stderr_server() -> McpConfig {
    let script = format!(
        "import sys,os; sys.stderr.buffer.write(b'y' * {}); sys.stderr.buffer.flush(); os._exit(1)",
        4 * 1024 + 100
    );
    config(json!({"t": {"command": "python3", "args": ["-I", "-c", &script]}}))
}

#[tokio::test]
async fn stdout_line_over_limit_aborts_connection() {
    let pool = McpClientPool::new(over_limit_server(), timeouts());
    let err = pool
        .client("t")
        .await
        .err()
        .expect("over-long line must abort the connection");
    let msg = format!("{err:#}");
    assert!(msg.contains("aborted"), "{msg}");
    assert!(msg.contains("'t'"), "{msg}");
    // 錯誤訊息不含伺服器送來的內容（伺服器只送大量 'x'）。
    assert!(!msg.contains(&"x".repeat(16)), "{msg}");
    // 連線已中止，不自動重啟成功：再試也失敗。
    let err2 = pool
        .client("t")
        .await
        .err()
        .expect("aborted connection must not recover");
    assert!(format!("{err2:#}").contains("aborted"), "{err2:#}");
}

#[tokio::test]
async fn stdout_line_over_limit_is_reported_every_time() {
    for round in 0..20 {
        let pool = McpClientPool::new(over_limit_server(), timeouts());
        let err = pool.client("t").await.err().expect("round {round} must abort");
        assert!(format!("{err:#}").contains("aborted"), "round {round}");
    }
}

#[tokio::test]
async fn stderr_line_over_4kib_is_truncated_to_4kib() {
    for round in 0..10 {
        let pool = McpClientPool::new(over_stderr_server(), timeouts());
        let start = Instant::now();
        let err = pool.client("t").await.err().expect("server must fail");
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
    // 呼叫進行中/完成後關閉 stdin：子行程忽略 stdin EOF，仍須被終止。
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
    let err = pool
        .client("t")
        .await
        .unwrap()
        .call_tool("echo", serde_json::json!({"text": "x"}))
        .await
        .unwrap_err();
    assert!(
        format!("{err:#}").contains("not running"),
        "{err:#}"
    );
}
