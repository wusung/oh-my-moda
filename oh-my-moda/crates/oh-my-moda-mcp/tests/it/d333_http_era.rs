//! D-333（REQ-261 FR-261-09，HTTP 部分）：判斷新舊版伺服器，以及新版請求的格式。
//!
//! 每個「沒有送出」的斷言都有舊版（或只差一個條件）的對照組。不連外部網路。

use super::sa359_stream_stub::{StreamReq, StreamResp, StreamStub};
use oh_my_moda_config::mcp::McpConfig;
use oh_my_moda_mcp::{McpClient, McpClientPool, McpServerError, McpTimeouts};
use serde_json::{json, Value};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const NEW: &str = "2026-07-28";
const DISCOVER: &str = "server/discover";
const MCP_METHOD: &str = "Mcp-Method";
/// 沒有動作的斷言等待的時間；對照組在這段時間內都會有動作。
const SETTLED: Duration = Duration::from_millis(1000);

fn config(entry: Value) -> McpConfig {
    McpConfig::from_str(&json!({"mcpServers": {"web": entry}}).to_string()).unwrap()
}

fn entry(stub: &StreamStub) -> Value {
    json!({"type": "http", "url": stub.url("/mcp")})
}

fn limits(startup_ms: u64, request_ms: u64) -> McpTimeouts {
    McpTimeouts { startup: Duration::from_millis(startup_ms), request: Duration::from_millis(request_ms), tool_call: Duration::from_millis(request_ms), idle: None, stdio_idle: None }
}

async fn connect_with(entry: Value, timeouts: McpTimeouts) -> anyhow::Result<McpClient> {
    McpClient::connect("web", config(entry).server("web").unwrap(), timeouts, None).await
}

async fn connect(stub: &StreamStub) -> anyhow::Result<McpClient> {
    connect_with(entry(stub), limits(10_000, 10_000)).await
}

async fn call(client: &McpClient) -> anyhow::Result<Value> {
    client.call_tool("echo", json!({})).await
}

async fn call_ok(client: &McpClient) {
    let out = call(client).await.expect("工具呼叫");
    assert_eq!(out["content"][0]["text"], "hi", "{out:?}");
}

/// 等待條件成立；15 秒內沒有成立就失敗。
async fn wait_for(what: &str, cond: impl Fn() -> bool) {
    for _ in 0..300 {
        if cond() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("逾時：{what}");
}

/// JSON 回應；兩種伺服器都給 session id，新版的用戶端不得使用。
fn body(status: u16, body: Value) -> StreamResp {
    let extra = vec![("Mcp-Session-Id", "sess-1")];
    StreamResp::Plain { status, content_type: "application/json", body: body.to_string(), extra }
}

fn plain(status: u16, text: &str) -> StreamResp {
    StreamResp::Plain { status, content_type: "text/plain", body: text.to_string(), extra: vec![] }
}

fn result(req: &StreamReq, result: Value) -> StreamResp {
    body(200, json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": result}))
}

fn error(req: &StreamReq, status: u16, code: i64, data: Value) -> StreamResp {
    let error = json!({"code": code, "message": "stub says no", "data": data});
    body(status, json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "error": error}))
}

fn call_result() -> Value {
    json!({"content": [{"type": "text", "text": "hi"}], "isError": false})
}

/// 握手以外的方法，新舊版相同。
fn common(req: &StreamReq) -> StreamResp {
    match req.rpc_method().as_str() {
        "tools/list" => result(req, json!({"tools": [{"name": "echo", "inputSchema": {"type": "object"}}]})),
        "tools/call" => result(req, call_result()),
        "resources/read" => result(req, json!({"contents": [{"uri": "file:///x", "text": "x"}]})),
        method if method.starts_with("notifications/") => plain(202, ""),
        _ => error(req, 404, -32601, Value::Null),
    }
}

/// 只支援新版：不認得 `initialize`，也拒絕沒有 `Mcp-Method` 的請求。
fn modern(req: &StreamReq) -> StreamResp {
    if req.header(MCP_METHOD).is_none() {
        return error(req, 400, -32600, Value::Null);
    }
    match req.rpc_method().as_str() {
        DISCOVER => result(req, json!({"supportedVersions": [NEW], "capabilities": {"tools": {}}, "instructions": "NEW"})),
        _ => common(req),
    }
}

/// 只支援舊版：`server/discover` 是不認得的方法（HTTP 200）。
fn legacy(req: &StreamReq) -> StreamResp {
    match req.rpc_method().as_str() {
        "initialize" => result(req, json!({"protocolVersion": "2025-11-25", "capabilities": {"tools": {}}, "instructions": "OLD"})),
        DISCOVER => error(req, 200, -32601, Value::Null),
        _ => common(req),
    }
}

type Server = fn(&StreamReq) -> StreamResp;

/// `method` 由 `answer` 回應，其餘交給 `server`。
fn with(server: Server, method: &'static str, answer: impl Fn(&StreamReq) -> StreamResp + Send + Sync + 'static) -> StreamStub {
    StreamStub::start(move |req| if req.rpc_method() == method { answer(req) } else { server(req) })
}

fn methods(stub: &StreamStub) -> Vec<String> {
    stub.seen().iter().map(|r| if r.method == "GET" { "GET".to_string() } else { r.rpc_method() }).collect()
}

/// 第 1 列：新版的每個請求都有 `_meta` 三欄與標頭；沒有 `initialize`、GET 與 session id。設定不得覆寫這些標頭。
#[tokio::test]
async fn modern_requests_carry_metadata_and_headers() {
    let stub = StreamStub::start(modern);
    let headers = json!({"mcp-method": "bad", "Mcp-Name": "bad", "MCP-PARAM-A": "bad", "X-Keep": "kept"});
    let entry = json!({"type": "http", "url": stub.url("/mcp"), "headers": headers});
    let client = connect_with(entry, limits(10_000, 10_000)).await.unwrap();
    assert_eq!(client.instructions(), Some("NEW"));
    assert_eq!(client.list_tools_with_retry().await.unwrap().len(), 1);
    call_ok(&client).await;
    client.read_resource("file:///x").await.unwrap();
    assert_eq!(methods(&stub), [DISCOVER, "tools/list", "tools/call", "resources/read"]);
    for (req, name) in stub.seen().iter().zip([None, None, Some("echo"), Some("file:///x")]) {
        let method = req.rpc_method();
        let values = |name: &str| -> Vec<&str> {
            req.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()).collect()
        };
        assert_eq!(values(MCP_METHOD), [method.as_str()]);
        assert_eq!(values("Mcp-Name"), Vec::from_iter(name), "{method}");
        assert_eq!(values("MCP-Protocol-Version"), [NEW], "{method}");
        assert_eq!((values("Mcp-Session-Id"), values("Mcp-Param-A")), (vec![], vec![]), "{method}");
        assert_eq!(values("X-Keep"), ["kept"], "{method}");
        let meta = &req.rpc()["params"]["_meta"];
        assert_eq!(meta["io.modelcontextprotocol/protocolVersion"], NEW, "{method}");
        assert_eq!(meta["io.modelcontextprotocol/clientInfo"]["name"], "ommd", "{method}");
        assert!(meta["io.modelcontextprotocol/clientCapabilities"].is_object(), "{method}");
    }
}

/// 第 2 列：不是新版才有的回應，都改用舊版握手；之後的請求與以前相同。
#[tokio::test]
async fn other_answers_fall_back_to_initialize() {
    let answers: [(&str, Server); 8] = [
        ("200 -32601", |req| error(req, 200, -32601, Value::Null)),
        ("404 -32601", |req| error(req, 404, -32601, Value::Null)),
        ("400 空白", |_| plain(400, "")),
        ("400 純文字", |_| plain(400, "Bad Request: no session")),
        ("404 純文字", |_| plain(404, "not found")),
        ("500", |_| plain(500, "down")),
        ("直接關閉", |_| StreamResp::Close),
        ("HTML", |_| StreamResp::Plain { status: 200, content_type: "text/html", body: "<html>".into(), extra: vec![] }),
    ];
    for (what, answer) in answers {
        let stub = with(legacy, DISCOVER, answer);
        let client = connect(&stub).await.unwrap_or_else(|e| panic!("{what}：{e:#}"));
        call_ok(&client).await;
        assert_eq!(client.instructions(), Some("OLD"), "{what}");
        assert_eq!(methods(&stub), [DISCOVER, "initialize", "notifications/initialized", "tools/call"], "{what}");
        for req in &stub.seen()[1..] {
            assert!(req.header(MCP_METHOD).is_none() && req.rpc()["params"].get("_meta").is_none(), "{what}：{req:?}");
        }
        assert_eq!(stub.seen()[3].header("Mcp-Session-Id"), Some("sess-1"), "{what}");
        assert_eq!(stub.seen()[3].header("MCP-Protocol-Version"), Some("2025-11-25"), "{what}");
    }
}

/// 第 3 列：探測沒有回應時，在 `MCP_TIMEOUT` 的一半之後改用舊版。
#[tokio::test]
async fn silent_probe_falls_back_after_half_of_the_limit() {
    let stub = with(legacy, DISCOVER, |_| StreamResp::Hold);
    let started = Instant::now();
    let client = connect_with(entry(&stub), limits(4000, 10_000)).await.unwrap();
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_secs(2) && elapsed < Duration::from_secs(4), "{elapsed:?}");
    call_ok(&client).await;
}

/// 啟動慢的新版伺服器：第一次探測逾時，拒絕 `initialize`，再探測一次就採用。
/// 對照：第一次探測有回應而不是新版，就不再探測。
#[tokio::test]
async fn slow_modern_server_is_probed_again() {
    for (first, ok) in [(None, true), (Some(-32601), false)] {
        let probes = AtomicUsize::new(0);
        let stub = with(modern, DISCOVER, move |req| match (probes.fetch_add(1, Ordering::SeqCst), first) {
            (0, None) => StreamResp::Hold,
            (0, Some(code)) => error(req, 200, code, Value::Null),
            _ => modern(req),
        });
        let client = connect_with(entry(&stub), limits(4000, 10_000)).await;
        assert_eq!((client.is_ok(), stub.count_rpc(DISCOVER)), (ok, 1 + usize::from(ok)), "{first:?}");
        assert_eq!(stub.count_rpc("initialize"), 1, "{first:?}");
    }
}

/// 第 4 列：400 `-32022` 依 `error.data.supported` 決定。
#[tokio::test]
async fn unsupported_version_uses_the_listed_versions() {
    let answer = |versions: &'static [&'static str]| move |req: &StreamReq| error(req, 400, -32022, json!({"supported": versions}));
    let stub = with(modern, DISCOVER, answer(&["2025-11-25", NEW]));
    call_ok(&connect(&stub).await.unwrap()).await;
    assert_eq!(stub.count_rpc("initialize"), 0);

    let stub = with(legacy, DISCOVER, answer(&["2025-11-25"]));
    call_ok(&connect(&stub).await.unwrap()).await;
    assert_eq!(stub.count_rpc("initialize"), 1);

    let stub = with(legacy, DISCOVER, answer(&["2099-01-01"]));
    let err = connect(&stub).await.err().unwrap().to_string();
    assert!(err.contains("does not support any protocol version") && err.contains("2099-01-01"), "{err}");
    assert_eq!(methods(&stub), [DISCOVER]);
}

/// 第 5 列：只有新版會用的錯誤碼，直接回報伺服器的訊息。對照：其他錯誤碼改用舊版（第 2 列）。
#[tokio::test]
async fn modern_only_errors_are_reported() {
    for code in [-32020, -32021] {
        let stub = with(legacy, DISCOVER, move |req| error(req, 400, code, json!({"info": "x"})));
        let err = connect(&stub).await.err().unwrap();
        assert!(err.to_string().contains("stub says no") && err.to_string().contains(&code.to_string()), "{err}");
        assert!(matches!(err.downcast_ref::<McpServerError>(), Some(McpServerError::RpcError { .. })), "{err:?}");
        assert_eq!(methods(&stub), [DISCOVER]);
    }
}

/// 第 6 列：401、403、429 與連線被拒，改用舊版也不會成功，所以不送 `initialize`。
#[tokio::test]
async fn refusals_are_reported_without_initialize() {
    for status in [401, 403] {
        let stub = with(legacy, DISCOVER, move |_| plain(status, "no"));
        let err = connect(&stub).await.err().unwrap();
        assert!(matches!(err.downcast_ref::<McpServerError>(), Some(McpServerError::Unauthorized { .. })), "{err:?}");
        assert_eq!(methods(&stub), [DISCOVER], "{status}");
    }

    // 429 由 pool 重試，第二次探測有回應後照常連線。
    let probes = AtomicUsize::new(0);
    let stub = with(legacy, DISCOVER, move |req| if probes.fetch_add(1, Ordering::SeqCst) == 0 { plain(429, "slow") } else { legacy(req) });
    let pool = McpClientPool::new(config(entry(&stub)), limits(10_000, 10_000));
    call_ok(&*pool.client("web").await.unwrap()).await;
    assert_eq!((stub.count_rpc(DISCOVER), stub.count_rpc("initialize")), (2, 1));

    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let refused = json!({"type": "http", "url": format!("http://127.0.0.1:{port}/mcp")});
    let err = connect_with(refused, limits(10_000, 10_000)).await.err().unwrap().to_string();
    assert!(err.contains("request 'server/discover' failed"), "{err}");
}

/// 第 7 列：同一設定的第二次連線，舊版不再探測；新版仍要探測才能取得能力。
#[tokio::test]
async fn second_connection_remembers_the_era() {
    for (server, first, second) in [
        (legacy as Server, vec![DISCOVER, "initialize", "notifications/initialized"], vec!["initialize", "notifications/initialized"]),
        (modern, vec![DISCOVER], vec![DISCOVER]),
    ] {
        let stub = StreamStub::start(server);
        connect(&stub).await.unwrap();
        assert_eq!(methods(&stub), first);
        connect(&stub).await.unwrap();
        assert_eq!(methods(&stub)[first.len()..], second);
    }
}

/// 第 8 列：會話中伺服器換成新版。舊 session 收到 404 → 重新握手 → 以新版格式重送。
#[tokio::test]
async fn upgraded_server_is_adopted_during_the_session() {
    let upgraded = Arc::new(AtomicBool::new(false));
    let switch = upgraded.clone();
    let stub = StreamStub::start(move |req| match switch.load(Ordering::SeqCst) {
        true if req.header("Mcp-Session-Id").is_some() => plain(404, "gone"),
        true => modern(req),
        false => legacy(req),
    });
    let client = connect(&stub).await.unwrap();
    call_ok(&client).await;
    upgraded.store(true, Ordering::SeqCst);
    let before = stub.seen().len();
    call_ok(&client).await;
    assert_eq!(methods(&stub)[before..], ["tools/call", "initialize", DISCOVER, "tools/call"]);
    let last = stub.seen().pop().unwrap();
    assert_eq!(last.header(MCP_METHOD), Some("tools/call"));
    assert_eq!(last.rpc()["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"], NEW);
}

/// 第 9 列：新版以關閉連線表示取消；舊版送取消通知。
#[tokio::test]
async fn modern_timeouts_close_the_stream_without_a_notification() {
    for (server, cancelled) in [(modern as Server, 0), (legacy, 1)] {
        let stub = with(server, "tools/call", |_| StreamResp::Hold);
        let client = connect_with(entry(&stub), limits(10_000, 1000)).await.unwrap();
        let err = call(&client).await.unwrap_err().to_string();
        assert!(err.contains("timed out after 1000 ms"), "{err}");
        wait_for("連線關閉", || stub.closed() == 1).await;
        tokio::time::sleep(SETTLED).await;
        assert_eq!(stub.count_rpc("notifications/cancelled"), cancelled, "{:?}", methods(&stub));
    }
}

/// 第 10 列：回應串流中斷時，新版不以 GET 接續；兩者都不重送呼叫。
#[tokio::test]
async fn modern_streams_are_not_resumed() {
    for (server, resumes) in [(modern as Server, false), (legacy, true)] {
        let stub = with(server, "tools/call", |_| StreamResp::Sse {
            segments: vec!["id: e1\nretry: 100\n\n".into()],
            delay: Duration::ZERO,
        });
        call(&connect(&stub).await.unwrap()).await.unwrap_err();
        assert_eq!((stub.count_get() > 0, stub.count_rpc("tools/call")), (resumes, 1), "{:?}", methods(&stub));
    }
}

/// 第 11 列：串流中的伺服器請求，新版不回覆；通知兩者都要處理。
#[tokio::test]
async fn modern_ignores_server_requests_but_not_notifications() {
    for (server, answers) in [(modern as Server, 0), (legacy, 1)] {
        let stub = with(server, "tools/call", |req| {
            let ping = json!({"jsonrpc": "2.0", "id": "srv-1", "method": "ping"});
            let changed = json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"});
            let done = json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": call_result()});
            let segments = [ping, changed, done].iter().map(|event| format!("data: {event}\n\n")).collect();
            StreamResp::Sse { segments, delay: Duration::ZERO }
        });
        let client = connect(&stub).await.unwrap();
        call_ok(&client).await;
        assert!(client.take_tools_changed());
        tokio::time::sleep(SETTLED).await;
        let replies = stub.seen().iter().filter(|r| r.rpc()["id"] == "srv-1").count();
        assert_eq!(replies, answers, "{:?}", methods(&stub));
    }
}

/// 第 12 列：新版要求額外輸入時回報錯誤；舊版沒有這個欄位，照原樣回傳。
#[tokio::test]
async fn input_required_is_an_error_on_modern_servers() {
    for (server, fails) in [(modern as Server, true), (legacy, false)] {
        let stub = with(server, "tools/call", |req| result(req, json!({"resultType": "input_required", "inputRequests": {}})));
        let out = call(&connect(&stub).await.unwrap()).await;
        assert_eq!(out.is_err(), fails, "{out:?}");
        if let Err(err) = out {
            assert!(err.to_string().contains("requires additional input to complete 'tools/call'"), "{err}");
        }
    }
}

/// SA-139：沒有宣告支援 tasks，`resultType` 是 `task` 或不認得的值時回工具錯誤，也不查詢工作狀態。
#[tokio::test]
async fn sa139_unsupported_result_types_are_tool_errors() {
    let replies: [(fn(&StreamReq) -> StreamResp, Option<&str>); 4] = [
        (|req| result(req, json!({"resultType": "task", "task": {"taskId": "t1"}})), Some("Unsupported result type 'task' for tools/call")),
        (|req| result(req, json!({"resultType": "la\u{1b}ter\n"})), Some("Unsupported result type 'later' for tools/call")),
        (|req| result(req, json!({"resultType": "complete", "content": [{"type": "text", "text": "hi"}]})), None),
        (|req| result(req, call_result()), None),
    ];
    for (reply, expected) in replies {
        let stub = with(modern, "tools/call", reply);
        let client = connect(&stub).await.unwrap();
        match expected {
            Some(expected) => assert_eq!(call(&client).await.unwrap_err().to_string(), expected),
            None => call_ok(&client).await,
        }
        tokio::time::sleep(SETTLED).await;
        assert!(!methods(&stub).iter().any(|m| m.starts_with("tasks/")), "{:?}", methods(&stub));
    }
}

/// SA-139：檢查對所有方法生效。
#[tokio::test]
async fn sa139_unknown_result_type_fails_listing() {
    let stub = with(modern, "tools/list", |req| result(req, json!({"resultType": "task", "tools": []})));
    let err = match connect(&stub).await {
        Ok(client) => client.list_tools().await.unwrap_err(),
        Err(err) => err,
    };
    assert!(err.to_string().contains("Unsupported result type 'task' for tools/list"), "{err}");
}

/// SA-139：`resources/read` 同樣回錯誤。
#[tokio::test]
async fn sa139_unknown_result_type_fails_reading() {
    let stub = with(modern, "resources/read", |req| result(req, json!({"resultType": "task", "contents": []})));
    let err = connect(&stub).await.unwrap().read_resource("file:///x").await.unwrap_err();
    assert!(err.to_string().contains("Unsupported result type 'task' for resources/read"), "{err}");
}
