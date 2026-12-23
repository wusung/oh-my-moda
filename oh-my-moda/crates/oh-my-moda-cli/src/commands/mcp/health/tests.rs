use super::super::config::McpServerConfig;
use super::*;
use oh_my_moda_config::mcp_expand::server_vars;
use std::collections::BTreeMap;
use tokio::io::AsyncWriteExt;

/// 建構一個 http 傳輸的伺服器組態（健檢本身不查核 approved，這裡設 true 以符合 get 的呼叫條件）。
fn http_cfg(url: String) -> McpServerConfig {
    McpServerConfig {
        transport: "http".to_string(),
        url: Some(url),
        command: None,
        args: Vec::new(),
        env: BTreeMap::new(),
        headers: BTreeMap::new(),
        scope: Some("local".to_string()),
        client_id: None,
        callback_port: None,
        approved: true,
        rejected: false,
        from_old_file: false,
    }
}

async fn check(cfg: &McpServerConfig) -> HealthStatus {
    super::check(&cfg.transport, &cfg.raw().expand(&server_vars())).await
}

/// 啟動一次性 TCP HTTP 伺服器：讀取請求標頭後回傳 canned 回應並關閉連線，回傳監聽連接埠。
async fn spawn_canned(response: &str) -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("綁定測試連接埠失敗");
    let port = listener.local_addr().expect("讀取連接埠失敗").port();
    let response = response.to_string();
    tokio::spawn(async move {
        if let Ok(mut stream) = listener.accept().await.map(|(s, _)| s) {
            let _ = stream.write_all(response.as_bytes()).await;
            let _ = stream.shutdown().await;
        }
    });
    port
}

/// AC-122-01：initialize 回傳 JSON-RPC error → 擷取 code 與 message。
#[tokio::test]
async fn json_rpc_error_message_is_captured() {
    let body = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32000,"message":"forbidden: bad token"}}"#;
    let port = spawn_canned(&format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{body}"
    ))
    .await;
    let cfg = http_cfg(format!("http://127.0.0.1:{port}/mcp"));
    match check(&cfg).await {
        HealthStatus::JsonRpcError { code, message } => {
            assert_eq!(code, -32000);
            assert_eq!(message, "forbidden: bad token");
        }
        other => panic!("期待 JsonRpcError，實際：{other:?}"),
    }
}

/// AC-122-02：正常連線 → Ok，Server message 為空狀態。
#[tokio::test]
async fn normal_initialize_is_ok() {
    let body = r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-06-12","capabilities":{}}}"#;
    let port = spawn_canned(&format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{body}"
    ))
    .await;
    let cfg = http_cfg(format!("http://127.0.0.1:{port}/mcp"));
    assert!(matches!(check(&cfg).await, HealthStatus::Ok));
}

/// AC-122-03：HTTP 401（非 JSON-RPC 本體）不得偽造 JSON-RPC 訊息。
#[tokio::test]
async fn http_401_without_jsonrpc_error_is_unreachable() {
    let port = spawn_canned("HTTP/1.1 401 Unauthorized\r\nContent-Type: text/plain\r\n\r\nUnauthorized")
        .await;
    let cfg = http_cfg(format!("http://127.0.0.1:{port}/mcp"));
    match check(&cfg).await {
        HealthStatus::Unreachable(reason) => {
            assert!(reason.contains("HTTP 401"), "實際：{reason}");
        }
        other => panic!("期待 Unreachable，實際：{other:?}"),
    }
}

/// FR-122-03：錯誤回應含 `data` 時，`code` 與 `message` 皆須保留。
#[tokio::test]
async fn error_with_data_keeps_code_and_message() {
    let body = r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"Invalid params","data":{"detail":"missing token"}}}"#;
    let port = spawn_canned(&format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{body}"
    ))
    .await;
    let cfg = http_cfg(format!("http://127.0.0.1:{port}/mcp"));
    match check(&cfg).await {
        HealthStatus::JsonRpcError { code, message } => {
            assert_eq!(code, -32602);
            assert_eq!(message, "Invalid params");
        }
        other => panic!("期待 JsonRpcError，實際：{other:?}"),
    }
}

/// SSE 傳輸以 `data: <json>` 逐行傳回，錯誤本體仍須被偵測。
#[tokio::test]
async fn sse_data_prefix_error_is_detected() {
    let body = r#"data: {"jsonrpc":"2.0","id":1,"error":{"code":-32001,"message":"sse refused"}}"#;
    let port = spawn_canned(&format!(
        "HTTP/1.1 200 OK\r\nCache-Control: no-cache\r\n\r\n{body}\n\n"
    ))
    .await;
    let cfg = http_cfg(format!("http://127.0.0.1:{port}/mcp"));
    match check(&cfg).await {
        HealthStatus::JsonRpcError { code, message } => {
            assert_eq!(code, -32001);
            assert_eq!(message, "sse refused");
        }
        other => panic!("期待 JsonRpcError，實際：{other:?}"),
    }
}

/// 無伺服器監聽 → 連線錯誤，而非 JSON-RPC 錯誤。
#[tokio::test]
async fn connection_refused_is_unreachable() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("綁定測試連接埠失敗");
    let port = listener.local_addr().expect("讀取連接埠失敗").port();
    drop(listener); // 釋放連接埠，連線即會被拒絕
    let cfg = http_cfg(format!("http://127.0.0.1:{port}/mcp"));
    match check(&cfg).await {
        HealthStatus::Unreachable(reason) => {
            assert!(!reason.is_empty(), "原因不得為空");
        }
        other => panic!("期待 Unreachable，實際：{other:?}"),
    }
}

/// AC-122-05：健檢不得異動伺服器組態（僅讀取）。
#[tokio::test]
async fn check_does_not_mutate_config() {
    let port = spawn_canned("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{}").await;
    let mut cfg = http_cfg(format!("http://127.0.0.1:{port}/mcp"));
    let before = cfg.clone();
    let _ = check(&cfg).await;
    assert_eq!(cfg, before, "健檢不得異動 McpServerConfig");
}
