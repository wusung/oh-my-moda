//! D-326：伺服器一結束就回報錯誤時，訊息仍要含它印到 stderr 的原因。
#![cfg(unix)]

use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClientPool, McpTimeouts};
use serde_json::json;
use std::time::{Duration, Instant};

/// 以 `sh -c script` 當伺服器，回傳連線失敗的訊息與花費的時間。
async fn failure(script: &str) -> (String, Duration) {
    let config = json!({"mcpServers": {"t": {"command": "sh", "args": ["-c", script]}}});
    let limit = Duration::from_secs(30);
    let timeouts = McpTimeouts { startup: limit, request: limit, tool_call: limit, ..McpTimeouts::default() };
    let pool = McpClientPool::new(McpConfig::from_str(&config.to_string()).unwrap(), timeouts);
    let start = Instant::now();
    let err = pool.client("t").await.err().expect("the server exits before the handshake");
    (format!("{err:#}"), start.elapsed())
}

/// 子程序在伺服器結束後才印出原因，所以每次都會遇到「已結束但 stderr 還沒讀完」。
#[tokio::test]
async fn stderr_written_around_the_exit_is_reported() {
    let (msg, _) = failure("(sleep 0.2; echo LATE-REASON >&2) </dev/null >/dev/null & exit 3").await;
    assert!(msg.contains("exit status: 3") && msg.contains("; stderr: LATE-REASON"), "{msg}");
}

#[tokio::test]
async fn reason_is_reported_every_time() {
    for round in 0..50 {
        let (msg, _) = failure("echo REASON >&2; exit 1").await;
        assert!(msg.contains("; stderr: REASON"), "round {round}: {msg}");
    }
}

/// 留下來的子程序一直握著 stderr 時，不能等到它結束；已讀到的內容照常回報。
#[tokio::test]
async fn a_leftover_child_does_not_delay_the_error() {
    let (msg, took) = failure("echo REASON >&2; sleep 20 </dev/null >/dev/null & exit 1").await;
    assert!(msg.contains("; stderr: REASON"), "{msg}");
    assert!(took < Duration::from_secs(10), "{took:?}");
}
