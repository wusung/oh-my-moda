//! SA-359 批次 2b（REQ-319 FR-319-21、23）：以 `ommd -p` 驗證推送串流與會話中斷線。
//! 先後順序都由 stub 收到的請求或檔案控制，不靠固定時間。
#![cfg(unix)]

#[allow(dead_code)]
#[path = "../../../oh-my-moda-mcp/tests/it/sa359_stream_stub.rs"]
mod stream_stub;

use crate::sa359_support::{ommd, Opts, Out, DONE};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};
use stream_stub::{StreamReq, StreamResp, StreamStub};

const PRINT: [&str; 4] = ["-p", "go", "--permission-mode", "bypassPermissions"];
const LIMIT: Duration = Duration::from_secs(20);

fn wait_until(what: &str, ok: impl Fn() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < LIMIT, "等不到{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn status(status: u16) -> StreamResp {
    StreamResp::Plain { status, content_type: "text/plain", body: String::new(), extra: vec![] }
}

/// 一般的 POST 回覆；工具清單為 `tools`，工具結果為 `pong`。
fn post(req: &StreamReq, tools: &[&str]) -> StreamResp {
    let result = match req.rpc_method().as_str() {
        "initialize" => json!({"protocolVersion": "2025-11-25", "capabilities": {"tools": {"listChanged": true}},
            "serverInfo": {"name": "stub", "version": "1"}}),
        "tools/list" => {
            let tools: Vec<Value> = tools.iter().map(|name| json!({"name": name, "inputSchema": {"type": "object"}})).collect();
            json!({ "tools": tools })
        }
        "tools/call" => json!({"content": [{"type": "text", "text": "pong"}], "isError": false}),
        _ => return status(202),
    };
    let body = json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": result}).to_string();
    StreamResp::Plain { status: 200, content_type: "application/json", body, extra: vec![] }
}

fn event(method: &str) -> StreamResp {
    let data = json!({"jsonrpc": "2.0", "method": method});
    StreamResp::Sse { segments: vec![format!("data: {data}\n\n")], delay: Duration::ZERO }
}

fn step(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn echo(id: &str) -> Value {
    step(id, "mcp__w__echo", json!({}))
}

fn run(stub: &StreamStub, steps: Vec<Value>) -> Out {
    let servers = json!({"w": {"type": "http", "url": stub.url("/mcp")}});
    ommd(&PRINT, Opts { mcp_config: Some(servers), steps, ..Default::default() })
}

/// 最後一個模型請求中，某個工具呼叫的結果。
fn tool_result(out: &Out, id: &str) -> String {
    let messages = out.requests.last().unwrap()["messages"].as_array().unwrap().clone();
    let blocks = messages.iter().filter_map(|m| m["content"].as_array()).flatten();
    let found: Vec<String> = blocks.filter(|b| b["tool_use_id"] == id).map(|b| b["content"].to_string()).collect();
    assert_eq!(found.len(), 1, "{id}：{}", out.all());
    found[0].clone()
}

/// 工具呼叫進行中由推送串流送出 `method`；之後伺服器多一個工具 `late`。
/// 第 2 個 GET 表示第 1 條串流已經讀完，這時才回覆工具呼叫，所以下一個模型請求一定在通知之後。
fn push_during_a_call(method: &'static str) -> (Out, usize) {
    let (gets, calls) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let stub = StreamStub::start(move |req| {
        if req.method == "GET" {
            if gets.fetch_add(1, SeqCst) > 0 {
                return status(405);
            }
            wait_until("工具呼叫", || calls.load(SeqCst) == 1);
            return event(method);
        }
        if req.rpc_method() == "tools/call" {
            calls.fetch_add(1, SeqCst);
            wait_until("第 2 個 GET", || gets.load(SeqCst) == 2);
        }
        let tools: &[&str] = if calls.load(SeqCst) == 0 { &["echo"] } else { &["echo", "late"] };
        post(req, tools)
    });
    let out = run(&stub, vec![echo("t1")]);
    assert!(out.ok && out.stdout.contains(DONE), "{}", out.all());
    assert_eq!(out.requests.len(), 2, "{}", out.all());
    assert!(tool_result(&out, "t1").contains("pong"), "{}", out.all());
    assert!(!out.requests[0]["tools"].to_string().contains("mcp__w__late"));
    (out, stub.count_rpc("tools/list"))
}

/// 推送 `list_changed` 後，下一個模型請求含新工具。
#[test]
fn pushed_list_changed_adds_the_tool_to_the_next_request() {
    let (out, listed) = push_during_a_call("notifications/tools/list_changed");
    let tools = out.requests[1]["tools"].to_string();
    assert!(tools.contains("mcp__w__late") && tools.contains("mcp__w__echo"), "{tools}");
    assert_eq!(listed, 2);
}

/// 對照：推送其他通知時不重新探索，下一個請求沒有新工具。
#[test]
fn other_notifications_do_not_refresh_the_tools() {
    let (out, listed) = push_during_a_call("notifications/other");
    let tools = out.requests[1]["tools"].to_string();
    assert!(!tools.contains("mcp__w__late") && tools.contains("mcp__w__echo"), "{tools}");
    assert_eq!(listed, 1);
}

/// 伺服器不提供推送串流（405）時，stderr 與有提供時完全相同。
#[test]
fn a_server_without_push_prints_nothing() {
    let stderr = |supported: bool| {
        let gets = Arc::new(AtomicUsize::new(0));
        let stub = StreamStub::start(move |req| {
            if req.method == "GET" {
                gets.fetch_add(1, SeqCst);
                return if supported { StreamResp::Hold } else { status(405) };
            }
            if req.rpc_method() == "tools/call" {
                wait_until("GET", || gets.load(SeqCst) == 1);
                std::thread::sleep(Duration::from_millis(300)); // 讓 ommd 處理完 405
            }
            post(req, &["echo"])
        });
        let out = run(&stub, vec![echo("t1")]);
        assert!(out.ok && out.stdout.contains(DONE), "supported={supported}：{}", out.all());
        assert!(tool_result(&out, "t1").contains("pong"), "supported={supported}：{}", out.all());
        assert_eq!(stub.count_get(), 1, "supported={supported}");
        out.stderr
    };
    assert_eq!(stderr(false), stderr(true));
}

/// 建立 `mark`，等到測試建立 `mark` 加上 `.done`；讓測試在兩次工具呼叫之間停止或重啟伺服器。
fn pause(id: &str, mark: &Path) -> Value {
    let mark = mark.display();
    let command = format!("touch '{mark}'; for i in $(seq 1000); do [ -e '{mark}.done' ] && exit 0; sleep 0.02; done; exit 1");
    step(id, "bash", json!({ "command": command }))
}

fn between_calls(mark: &Path, act: impl FnOnce()) {
    wait_until("暫停點", || mark.exists());
    act();
    std::fs::write(format!("{}.done", mark.display()), "").unwrap();
}

/// 同一個會話中伺服器停掉：該次呼叫失敗，會話繼續；同一個埠重新啟動後，呼叫又成功，結束碼 0。
#[test]
fn the_session_survives_a_server_restart() {
    let dir = tempfile::tempdir().unwrap();
    let (down, up) = (dir.path().join("down"), dir.path().join("up"));
    let stub = StreamStub::start(|req| if req.method == "GET" { status(405) } else { post(req, &["echo"]) });
    let steps = vec![echo("before"), pause("p1", &down), echo("while-down"), pause("p2", &up), echo("after")];
    let out = std::thread::scope(|scope| {
        scope.spawn(|| {
            between_calls(&down, || stub.stop());
            between_calls(&up, || {
                assert_eq!(stub.count_rpc("tools/call"), 1, "停止期間沒有收到呼叫");
                stub.restart();
            });
        });
        run(&stub, steps)
    });
    assert!(out.ok && out.stdout.contains(DONE), "{}", out.all());
    assert!(tool_result(&out, "before").contains("pong"), "{}", out.all());
    let failed = tool_result(&out, "while-down");
    assert!(!failed.contains("pong") && failed.contains("MCP server 'w'"), "{failed}");
    assert!(tool_result(&out, "after").contains("pong"), "{}", out.all());
    assert_eq!(stub.count_rpc("tools/call"), 2);
}
