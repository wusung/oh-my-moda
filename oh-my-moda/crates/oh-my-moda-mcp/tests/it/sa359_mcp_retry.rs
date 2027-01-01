//! SA-359 批次 2a（REQ-319 FR-319-19、FR-319-20、AC-319-17）：HTTP 首次連線重試與探索重試。
//! 使用 `sa359_mcp_http` 的本機 stub；每個測試的失敗次數與等待時間都以 stub 的紀錄斷言。

use super::sa359_mcp_http::{mcp, Req, Resp, Stub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpClientPool, McpServerError, McpTimeouts};
use serde_json::json;
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn config(url: &str) -> McpConfig {
    McpConfig::from_str(&json!({"mcpServers": {"web": {"type": "http", "url": url}}}).to_string()).unwrap()
}

/// 前 `n` 次 `method` 以 `status` 失敗（附加 `headers`），之後照常回應。
fn fail_first(
    method: &'static str,
    n: usize,
    status: u16,
    headers: Vec<(&'static str, &'static str)>,
) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    let seen = Arc::new(AtomicUsize::new(0));
    move |req: &Req| {
        if req.rpc_method() == method && seen.fetch_add(1, Ordering::SeqCst) < n {
            let mut resp = Resp::new(status, "text/plain", "down");
            for (name, value) in &headers {
                resp = resp.with(name, value);
            }
            return resp;
        }
        mcp(req)
    }
}

/// 每次都回傳同一個狀態碼。
fn always(status: u16) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    move |_req: &Req| Resp::new(status, "text/plain", "down")
}

/// 前 `n` 次 `method` 不回應、直接關閉連線，之後照常回應。
fn close_first(method: &'static str, n: usize) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    let seen = Arc::new(AtomicUsize::new(0));
    move |req: &Req| {
        if req.rpc_method() == method && seen.fetch_add(1, Ordering::SeqCst) < n {
            return Resp::close();
        }
        mcp(req)
    }
}

/// 透過 pool 連線（含重試）。
async fn connect_pooled(url: &str) -> anyhow::Result<Arc<McpClient>> {
    McpClientPool::new(config(url), McpTimeouts::default()).client("web").await
}

#[tokio::test]
async fn two_503s_then_success_on_the_third_initialize_after_one_and_two_seconds() {
    let stub = Stub::start(fail_first("initialize", 2, 503, vec![]));
    let started = Instant::now();
    connect_pooled(&stub.url("/mcp")).await.expect("third attempt must connect");
    let waited = started.elapsed();
    assert_eq!(stub.count("initialize"), 3);
    assert!(waited >= Duration::from_secs(2), "waited {waited:?}");
    assert!(waited < Duration::from_secs(10), "waited {waited:?}");
}

#[tokio::test]
async fn persistent_503_is_four_attempts_and_one_error_with_the_status() {
    let stub = Stub::start(always(503));
    let err = connect_pooled(&stub.url("/mcp")).await.err().expect("expected an error");
    assert_eq!(stub.count("initialize"), 4, "{:?}", stub.methods());
    assert!(err.to_string().contains("HTTP 503"), "{err}");
    assert!(err.downcast_ref::<McpServerError>().is_some(), "the caller still sees the typed error: {err:?}");
}

#[tokio::test]
async fn retry_after_seconds_replace_the_one_second_wait() {
    let stub = Stub::start(fail_first("initialize", 1, 429, vec![("retry-after", "3")]));
    let started = Instant::now();
    connect_pooled(&stub.url("/mcp")).await.expect("second attempt must connect");
    assert!(started.elapsed() >= Duration::from_secs(3), "{:?}", started.elapsed());
    assert_eq!(stub.count("initialize"), 2);
}

#[tokio::test]
async fn retry_after_http_date_in_the_past_retries_without_waiting_for_the_backoff() {
    let stub = Stub::start(fail_first("initialize", 1, 429, vec![("retry-after", "Sun, 06 Nov 1994 08:49:37 GMT")]));
    let started = Instant::now();
    connect_pooled(&stub.url("/mcp")).await.expect("second attempt must connect");
    assert!(started.elapsed() < Duration::from_millis(900), "{:?}", started.elapsed());
    assert_eq!(stub.count("initialize"), 2);
}

#[tokio::test]
async fn unauthorized_is_not_retried() {
    let stub = Stub::start(always(401));
    let err = connect_pooled(&stub.url("/mcp")).await.err().expect("expected an error");
    assert_eq!(stub.methods(), ["server/discover"]);
    assert!(matches!(err.downcast_ref::<McpServerError>(), Some(McpServerError::Unauthorized { .. })), "{err:?}");
}

#[tokio::test]
async fn not_found_is_not_retried() {
    let stub = Stub::start(always(404));
    connect_pooled(&stub.url("/mcp")).await.err().expect("expected an error");
    assert_eq!(stub.count("initialize"), 1);
}

#[tokio::test]
async fn json_rpc_error_on_initialize_is_not_retried() {
    let stub = Stub::start(|req: &Req| {
        let id = req.rpc()["id"].clone();
        Resp::json(json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32600, "message": "no"}}))
    });
    let err = connect_pooled(&stub.url("/mcp")).await.err().expect("expected an error");
    assert_eq!(stub.count("initialize"), 1);
    assert!(matches!(err.downcast_ref::<McpServerError>(), Some(McpServerError::RpcError { .. })), "{err:?}");
}

#[tokio::test]
async fn cross_origin_redirect_is_refused_without_a_retry_and_the_target_sees_nothing() {
    let target = Stub::start(mcp);
    let target_url = target.url("/mcp");
    let redirector = Stub::start(move |_req: &Req| Resp::new(302, "text/plain", "").with("location", &target_url));
    connect_pooled(&redirector.url("/mcp")).await.err().expect("expected an error");
    assert_eq!(redirector.count("initialize"), 1);
    assert_eq!(target.count("initialize"), 0);
}

#[tokio::test]
async fn refused_connection_is_retried_four_times() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let started = Instant::now();
    let err = connect_pooled(&format!("http://127.0.0.1:{port}/mcp")).await.err().expect("expected an error");
    let waited = started.elapsed();
    assert!(waited >= Duration::from_secs(6), "1+2+4 seconds of waiting, got {waited:?}");
    assert!(err.to_string().contains("failed"), "{err}");
}

#[tokio::test]
async fn health_check_connect_does_not_retry() {
    let stub = Stub::start(always(503));
    let cfg = config(&stub.url("/mcp"));
    let err = McpClient::connect("web", cfg.server("web").unwrap(), McpTimeouts::default(), None).await.err().expect("expected an error");
    assert_eq!(stub.count("initialize"), 1);
    assert!(matches!(err.downcast_ref::<McpServerError>(), Some(McpServerError::HttpStatus { status: 503, .. })), "{err:?}");
}

#[tokio::test]
async fn tools_list_500_twice_is_retried_and_400_is_not() {
    let stub = Stub::start(fail_first("tools/list", 2, 500, vec![]));
    let cfg = config(&stub.url("/mcp"));
    let client = McpClient::connect("web", cfg.server("web").unwrap(), McpTimeouts::default(), None).await.unwrap();
    let tools = client.list_tools_with_retry().await.expect("third listing must work");
    assert_eq!(tools.len(), 1);
    assert_eq!(stub.count("tools/list"), 3);

    let stub = Stub::start(always_on("tools/list", 400));
    let cfg = config(&stub.url("/mcp"));
    let client = McpClient::connect("web", cfg.server("web").unwrap(), McpTimeouts::default(), None).await.unwrap();
    client.list_tools_with_retry().await.unwrap_err();
    assert_eq!(stub.count("tools/list"), 1);
}

#[tokio::test]
async fn resources_list_500_is_retried_and_404_is_not() {
    let calls = Arc::new(AtomicUsize::new(0));
    let stub = Stub::start(move |req: &Req| {
        if req.rpc_method() != "resources/list" {
            return mcp(req);
        }
        if calls.fetch_add(1, Ordering::SeqCst) < 1 {
            return Resp::new(500, "text/plain", "down");
        }
        Resp::json(json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": {"resources": []}}))
    });
    let cfg = config(&stub.url("/mcp"));
    let client = McpClient::connect("web", cfg.server("web").unwrap(), McpTimeouts::default(), None).await.unwrap();
    client.list_resources_with_retry().await.expect("second listing must work");
    assert_eq!(stub.count("resources/list"), 2);

    let stub = Stub::start(always_on("resources/list", 404));
    let cfg = config(&stub.url("/mcp"));
    let client = McpClient::connect("web", cfg.server("web").unwrap(), McpTimeouts::default(), None).await.unwrap();
    client.list_resources_with_retry().await.unwrap_err();
    // 帶 session 的 404 會重新初始化並重送一次（send_with_session），所以 resources/list 共送 2 次；
    // 探索重試本身不重試 4xx，第二次 404 後直接回錯。
    assert_eq!(stub.count("resources/list"), 2, "{:?}", stub.methods());
    assert_eq!(stub.count("initialize"), 2, "{:?}", stub.methods());
}

/// 一般伺服器的回應，但 `method` 固定回 `status`。
fn always_on(method: &'static str, status: u16) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    move |req: &Req| if req.rpc_method() == method { Resp::new(status, "text/plain", "no") } else { mcp(req) }
}

#[tokio::test]
async fn tools_list_429_is_not_retried_during_discovery() {
    let stub = Stub::start(fail_first("tools/list", 1, 429, vec![("retry-after", "1")]));
    let cfg = config(&stub.url("/mcp"));
    let client = McpClient::connect("web", cfg.server("web").unwrap(), McpTimeouts::default(), None).await.unwrap();
    client.list_tools_with_retry().await.unwrap_err();
    assert_eq!(stub.count("tools/list"), 1);
}

#[tokio::test]
async fn initialize_429_is_still_retried_at_startup() {
    let stub = Stub::start(fail_first("initialize", 1, 429, vec![]));
    connect_pooled(&stub.url("/mcp")).await.expect("second attempt must connect");
    assert_eq!(stub.count("initialize"), 2);
}

#[tokio::test]
async fn dropped_connection_during_tools_list_is_retried() {
    let stub = Stub::start(close_first("tools/list", 1));
    let cfg = config(&stub.url("/mcp"));
    let client = McpClient::connect("web", cfg.server("web").unwrap(), McpTimeouts::default(), None).await.unwrap();
    let tools = client.list_tools_with_retry().await.expect("second listing must work");
    assert_eq!(tools.len(), 1);
    assert_eq!(stub.count("tools/list"), 2);
}

#[tokio::test]
async fn dropped_connection_during_tool_call_is_not_resent() {
    let stub = Stub::start(close_first("tools/call", 1));
    let cfg = config(&stub.url("/mcp"));
    let client = McpClient::connect("web", cfg.server("web").unwrap(), McpTimeouts::default(), None).await.unwrap();
    client.call_tool("echo", json!({})).await.unwrap_err();
    assert_eq!(stub.count("tools/call"), 1);
}

#[tokio::test]
async fn discovery_retries_stay_within_mcp_timeout() {
    // MCP_TIMEOUT 1500 ms：每次 500 後的等待（1 秒、2 秒）合計超過上限，必須在上限內結束。
    let stub = Stub::start(always_on("tools/list", 500));
    let cfg = config(&stub.url("/mcp"));
    let timeouts = McpTimeouts { startup: Duration::from_millis(1500), ..McpTimeouts::default() };
    let client = McpClient::connect("web", cfg.server("web").unwrap(), timeouts, None).await.unwrap();
    let started = Instant::now();
    let err = client.list_tools_with_retry().await.unwrap_err();
    let elapsed = started.elapsed();
    assert!(elapsed < Duration::from_millis(2500), "{elapsed:?}");
    assert!(err.to_string().contains("timed out after 1500 ms"), "{err}");
    assert!(stub.count("tools/list") < 4, "{}", stub.count("tools/list"));
}

#[tokio::test]
async fn initialize_timeout_is_retried_once() {
    // 第一次 initialize 不回應（超過 MCP_TIMEOUT），第二次正常。
    let calls = Arc::new(AtomicUsize::new(0));
    let stub = Stub::start(move |req: &Req| {
        if req.rpc_method() == "initialize" && calls.fetch_add(1, Ordering::SeqCst) == 0 {
            std::thread::sleep(Duration::from_secs(3));
        }
        mcp(req)
    });
    let timeouts = McpTimeouts { startup: Duration::from_millis(800), ..McpTimeouts::default() };
    McpClientPool::new(config(&stub.url("/mcp")), timeouts).client("web").await.expect("second attempt must connect");
    assert_eq!(stub.count("initialize"), 2);
}
