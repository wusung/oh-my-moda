//! D-087：MCP 的 WebSocket 傳輸。伺服器行為見 [`d087_support`](crate::d087_support)。
//! 等待 stub 時會佔住執行緒，背景工作要在其他執行緒上結束，所以都用多執行緒 runtime。

use crate::d087_support::{Mode, Seen, Stub};
use oh_my_moda_config::mcp::{McpServer, McpServerEntry};
use oh_my_moda_config::mcp_expand::server_vars;
use oh_my_moda_config::mcp_source::McpSource;
use oh_my_moda_mcp::{McpClient, McpServerError, McpTimeouts};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

const SECRET: &str = "FAKE-D087-SECRET-0001";

fn server(url: &str, headers: &[(&str, &str)]) -> McpServer {
    let entry = McpServerEntry {
        kind: Some("ws".to_string()),
        legacy_kind: None,
        command: None,
        args: Vec::new(),
        env: BTreeMap::new(),
        url: Some(url.to_string()),
        headers: headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        headers_helper: None,
        allowed_commands: Vec::new(),
        timeout: None,
    };
    McpServer::new("w", entry, &server_vars(), "test", McpSource::Flag)
}

/// 時限夠長：會通過的測試不靠逾時結束。
fn patient() -> McpTimeouts {
    McpTimeouts { startup: Duration::from_secs(30), request: Duration::from_secs(30), idle: None }
}

async fn connect(stub: &Stub, headers: &[(&str, &str)], timeouts: McpTimeouts) -> McpClient {
    McpClient::connect("w", &server(&stub.url(), headers), timeouts, None).await.expect("connect")
}

async fn refused(url: &str, headers: &[(&str, &str)], timeouts: McpTimeouts) -> anyhow::Error {
    McpClient::connect("w", &server(url, headers), timeouts, None).await.err().expect("應連線失敗")
}

fn text(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap_or_default()
}

/// 握手、設定的標頭、列工具與呼叫工具。設定不能改掉 ommd 自己的升級標頭。
#[tokio::test(flavor = "multi_thread")]
async fn handshake_lists_and_calls_tools() {
    let stub = Stub::start(Mode::Normal);
    let headers = [("X-Team", "blue"), ("Sec-WebSocket-Protocol", "other"), ("Sec-WebSocket-Version", "8")];
    let client = connect(&stub, &headers, patient()).await;
    let tools = client.list_tools().await.unwrap();
    assert_eq!(tools.len(), 1, "{tools:?}");
    assert_eq!(text(&client.call_tool("echo", json!({"text": "哈囉"})).await.unwrap()), "哈囉");

    assert_eq!(stub.header("x-team"), ["blue"]);
    assert_eq!(stub.header("sec-websocket-protocol"), ["mcp"]);
    assert_eq!(stub.header("sec-websocket-version"), ["13"]);
    assert_eq!(stub.methods(), ["initialize", "notifications/initialized", "tools/list", "tools/call"]);
    let init = stub.seen().into_iter().find_map(|s| if let Seen::Rpc(v) = s { Some(v) } else { None }).unwrap();
    assert_eq!(init["params"]["clientInfo"]["name"], "ommd", "{init}");
    assert_eq!(client.initialize_result()["instructions"], "D087-INSTRUCTIONS");
}

/// 工具清單改變的通知、Ping 與伺服器請求都有處理，同一條連線的呼叫照常完成。
#[tokio::test(flavor = "multi_thread")]
async fn server_messages_are_handled_during_a_call() {
    let stub = Stub::start(Mode::Normal);
    let client = connect(&stub, &[], patient()).await;
    client.call_tool("echo", json!({})).await.unwrap();
    assert!(!client.take_tools_changed(), "還沒有通知");
    assert_eq!(text(&client.call_tool("changed", json!({})).await.unwrap()), "changed");
    assert!(client.take_tools_changed());
    assert!(!client.take_tools_changed(), "讀取後清除");
    stub.wait("Pong", |s| *s == Seen::Pong("d087".to_string()));
    stub.wait("伺服器請求的回覆", |s| matches!(s, Seen::Rpc(v) if v["id"] == "srv-1" && v["result"].is_object()));
}

/// 呼叫中斷線：立即失敗、標示結果不明，之後的呼叫不再送出，也不重連。
#[tokio::test(flavor = "multi_thread")]
async fn a_dropped_connection_fails_the_call_at_once() {
    let stub = Stub::start(Mode::Normal);
    let client = connect(&stub, &[], patient()).await;
    client.call_tool("echo", json!({})).await.unwrap();
    assert!(!client.is_closed());

    let start = Instant::now();
    let err = client.call_tool("drop", json!({})).await.unwrap_err().to_string();
    assert!(start.elapsed() < Duration::from_secs(15), "不應等到逾時：{:?}", start.elapsed());
    assert!(err.contains("closed the WebSocket connection") && err.contains("outcome is unknown"), "{err}");
    assert!(client.is_closed());

    let err = client.call_tool("echo", json!({})).await.unwrap_err().to_string();
    assert!(err.contains("is not running") && !err.contains("outcome is unknown"), "{err}");
    assert_eq!(stub.methods().iter().filter(|m| *m == "tools/call").count(), 2);
    assert_eq!(stub.seen().iter().filter(|s| matches!(s, Seen::Upgrade(_))).count(), 1, "不重連");
}

/// 單次呼叫逾時只影響那次呼叫，連線仍可用。
#[tokio::test(flavor = "multi_thread")]
async fn a_call_timeout_keeps_the_connection() {
    let stub = Stub::start(Mode::Normal);
    let client = connect(&stub, &[], McpTimeouts { request: Duration::from_secs(1), ..patient() }).await;
    let err = client.call_tool("stall", json!({})).await.unwrap_err().to_string();
    assert!(err.contains("timed out after 1000 ms") && err.contains("MCP_TOOL_TIMEOUT"), "{err}");
    assert!(!client.is_closed());
    assert_eq!(text(&client.call_tool("echo", json!({})).await.unwrap()), "D087-ECHO");
}

/// 伺服器把標頭值寫進錯誤訊息時要遮蔽，其他文字保留。
#[tokio::test(flavor = "multi_thread")]
async fn server_errors_do_not_show_header_values() {
    let stub = Stub::start(Mode::Normal);
    let auth = format!("Bearer {SECRET}");
    let client = connect(&stub, &[("Authorization", auth.as_str())], patient()).await;
    assert_eq!(stub.header("authorization"), [auth.as_str()]);
    let err = client.call_tool("leak", json!({})).await.unwrap_err().to_string();
    assert!(err.contains("bad credentials: ") && err.contains("-32000"), "{err}");
    assert!(!err.contains(SECRET), "{err}");
}

/// 沒有正確升級的回應都要失敗，訊息說明原因且不含標頭值。
#[tokio::test(flavor = "multi_thread")]
async fn wrong_upgrade_answers_are_refused() {
    let auth = format!("Bearer {SECRET}");
    let cases = [
        ("HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n", "HTTP 200"),
        ("HTTP/1.1 503 Busy\r\nContent-Length: 0\r\n\r\n", "HTTP 503"),
        (
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: wrong\r\n\r\n",
            "wrong Sec-WebSocket-Accept",
        ),
    ];
    for (answer, reason) in cases {
        let stub = Stub::start(Mode::Raw(answer));
        let err = refused(&stub.url(), &[("Authorization", auth.as_str())], patient()).await.to_string();
        assert!(err.contains(reason) && !err.contains(SECRET), "{reason}：{err}");
    }
}

/// 401／403 與 HTTP 傳輸使用同一個錯誤型別，健康檢查才能說明要登入或標頭被拒。
#[tokio::test(flavor = "multi_thread")]
async fn sign_in_errors_have_a_type() {
    let auth = format!("Bearer {SECRET}");
    for (headers, configured) in [(vec![], false), (vec![("Authorization", auth.as_str())], true)] {
        let stub = Stub::start(Mode::Raw("HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n"));
        let err = refused(&stub.url(), &headers, patient()).await;
        let typed = err.downcast_ref::<McpServerError>();
        assert!(
            matches!(typed, Some(McpServerError::Unauthorized { status: 401, configured_auth, .. }) if *configured_auth == configured),
            "{err}"
        );
        assert!(!err.to_string().contains(SECRET), "{err}");
    }
}

/// 只接受 ws／wss 網址，開頭不分大小寫；其他網址不連線，訊息不含帳密。
#[tokio::test(flavor = "multi_thread")]
async fn only_ws_addresses_are_contacted() {
    let stub = Stub::start(Mode::Normal);
    let rest = stub.url().trim_start_matches("ws://").to_string();
    let err = refused(&format!("http://user:{SECRET}@{rest}"), &[], patient()).await.to_string();
    assert!(err.contains("not a ws or wss address") && !err.contains(SECRET), "{err}");
    assert_eq!(stub.seen(), []);
    let upper = McpClient::connect("w", &server(&format!("WS://{rest}"), &[]), patient(), None).await;
    assert!(upper.is_ok(), "{:?}", upper.err());
}

/// 伺服器不回應升級或 `initialize` 時，在 `MCP_TIMEOUT` 內失敗並放掉連線。
#[tokio::test(flavor = "multi_thread")]
async fn a_silent_server_times_out_and_is_released() {
    for mode in [Mode::SilentUpgrade, Mode::SilentInitialize] {
        let stub = Stub::start(mode);
        let start = Instant::now();
        let err = refused(&stub.url(), &[], McpTimeouts { startup: Duration::from_secs(1), ..patient() }).await.to_string();
        assert!(err.contains("timed out after 1000 ms") && err.contains("MCP_TIMEOUT"), "{err}");
        assert!(start.elapsed() < Duration::from_secs(10), "{:?}", start.elapsed());
        stub.wait("連線結束", |s| *s == Seen::Gone);
    }
}

/// `shutdown` 送出 Close；沒有 `shutdown` 就釋放時，連線同樣結束。
#[tokio::test(flavor = "multi_thread")]
async fn releasing_the_client_ends_the_connection() {
    for polite in [true, false] {
        let stub = Stub::start(Mode::Normal);
        let client = connect(&stub, &[], patient()).await;
        client.call_tool("echo", json!({})).await.unwrap();
        assert!(!stub.seen().contains(&Seen::Gone));
        if polite {
            client.shutdown().await;
            assert!(client.is_closed());
        }
        drop(client);
        stub.wait("連線結束", |s| *s == Seen::Gone);
        assert_eq!(stub.seen().contains(&Seen::Close), polite, "{:?}", stub.seen());
    }
}

/// 呼叫進行中 `shutdown`：呼叫立即失敗，不等逾時。
#[tokio::test(flavor = "multi_thread")]
async fn shutdown_fails_a_call_in_flight() {
    let stub = Stub::start(Mode::Normal);
    let client = connect(&stub, &[], patient()).await;
    let start = Instant::now();
    let close = async {
        while !stub.methods().contains(&"tools/call".to_string()) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        client.shutdown().await;
    };
    let (result, ()) = tokio::join!(client.call_tool("stall", json!({})), close);
    let err = result.unwrap_err().to_string();
    assert!(err.contains("closed the WebSocket connection"), "{err}");
    assert!(start.elapsed() < Duration::from_secs(15), "{:?}", start.elapsed());
}
