//! SA-359 批次 2a（REQ-319 FR-319-18、AC-319-16）：`-p` 的等待方式與晚到的工具。
//! 伺服器的 `initialize` 延遲或永不回應由 stub 控制；`-p` 的等待上限由 `--mcp-config`（MCP_TIMEOUT）與其他來源（2 秒）決定。
#![cfg(unix)]

use crate::sa359_support::{call, mcp, ommd, Opts, Req, Resp, Stub};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

/// `-p` 並允許工具執行（deny 規則仍生效）。
const PRINT: [&str; 4] = ["-p", "go", "--permission-mode", "bypassPermissions"];

/// 第一次 `initialize` 延遲 `secs` 秒，之後照常回應。
fn slow_initialize(secs: u64) -> impl Fn(&Req) -> Resp + Send + Sync + 'static {
    move |req: &Req| {
        if req.rpc_method() == "initialize" {
            std::thread::sleep(Duration::from_secs(secs));
        }
        mcp(req)
    }
}

/// 請求的 `tools` 陣列中是否列有工具 `name`（Anthropic 的 `name`，或 OpenAI 形式的 `function.name`）。
fn offers(request: &Value, name: &str) -> bool {
    request["tools"].as_array().is_some_and(|tools| {
        tools.iter().any(|t| t["name"].as_str() == Some(name) || t["function"]["name"].as_str() == Some(name))
    })
}

/// 請求中 `tool_use_id` 為 `id` 的 `tool_result` 區塊（只看 `messages[].content[]`）。
fn tool_result<'a>(request: &'a Value, id: &str) -> Option<&'a Value> {
    request["messages"].as_array()?.iter().filter_map(|m| m["content"].as_array()).flatten().find(|b| {
        b["type"].as_str() == Some("tool_result") && b["tool_use_id"].as_str() == Some(id)
    })
}

/// 模型回覆的工具呼叫區塊；`id` 不同，才能分辨兩個步驟的結果。
fn tool_use(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

/// 其他來源（使用者層設定）的伺服器延遲 3 秒：第一個模型請求在 2 秒後送出，不含工具；
/// `bash sleep 4` 之後的請求含該工具，並能呼叫成功。執行時間至少 6 秒（2 秒等待 ＋ sleep 4）。
#[test]
fn late_server_tools_arrive_on_a_later_request_of_the_same_turn() {
    let stub = Stub::start(slow_initialize(3));
    let started = Instant::now();
    let out = ommd(
        &PRINT,
        Opts {
            user: Some(json!({"late": {"type": "http", "url": stub.url("/mcp")}})),
            steps: vec![
                tool_use("toolu_bash", "bash", json!({"command": "sleep 4"})),
                tool_use("toolu_mcp", "mcp__late__echo", json!({})),
            ],
            ..Default::default()
        },
    );
    let elapsed = started.elapsed();
    assert!(out.ok, "{}", out.all());
    assert!(elapsed >= Duration::from_secs(6), "sleep 4 必須真的執行：{elapsed:?}");
    let first = out.requests.first().expect("first model request");
    assert!(!offers(first, "mcp__late__echo"), "第一個請求不得含尚未連上的工具: {}", out.all());
    let bash = out.requests.get(1).expect("request after bash");
    let bash_result = tool_result(bash, "toolu_bash").expect("bash tool_result");
    assert!(bash_result["is_error"] != json!(true), "bash 應成功: {bash_result}");
    let last = out.requests.last().expect("last model request");
    assert!(offers(last, "mcp__late__echo"), "連上後的請求必須含工具: {}", out.all());
    // 其他來源只等 2 秒，超過時不印（仍在背景連線）。
    assert!(!out.stderr.contains("timed out"), "{}", out.stderr);
    let echo = tool_result(last, "toolu_mcp").expect("mcp tool_result in the last request");
    assert!(echo["is_error"] != json!(true), "工具呼叫應成功: {echo}");
    assert!(echo.to_string().contains("hi"), "echo 應回 hi: {echo}");
}

/// `--mcp-config` 的伺服器延遲 3 秒：`-p` 等到連上，第一個模型請求就含該工具（對照組）。
#[test]
fn flagged_server_is_waited_for_before_the_first_request() {
    let stub = Stub::start(slow_initialize(3));
    let started = Instant::now();
    let out = ommd(
        &PRINT,
        Opts {
            mcp_config: Some(json!({"flagged": {"type": "http", "url": stub.url("/mcp")}})),
            steps: vec![call("mcp__flagged__echo", json!({}))],
            ..Default::default()
        },
    );
    assert!(out.ok, "{}", out.all());
    assert!(started.elapsed() >= Duration::from_secs(3), "{:?}", started.elapsed());
    let first = out.requests.first().expect("first model request");
    assert!(offers(first, "mcp__flagged__echo"), "{}", out.all());
    let result = out.requests.get(1).and_then(|r| tool_result(r, "toolu_1")).expect("tool_result of the flagged call");
    assert!(result["is_error"] != json!(true) && result.to_string().contains("hi"), "{result}");
}

/// `--mcp-config` 的伺服器永不回應，`MCP_TIMEOUT=3000`：約 3 秒後繼續，結束碼 0，第一個請求不含工具；
/// 背景連線不擋住結束（NFR-319-04）。
#[test]
fn never_answering_flagged_server_stops_the_wait_at_mcp_timeout() {
    let stub = Stub::start(slow_initialize(60));
    let started = Instant::now();
    let out = ommd(
        &PRINT,
        Opts {
            mcp_config: Some(json!({"silent": {"type": "http", "url": stub.url("/mcp")}})),
            envs: vec![("MCP_TIMEOUT".to_string(), "3000".to_string())],
            steps: vec![],
            ..Default::default()
        },
    );
    let elapsed = started.elapsed();
    assert!(out.ok, "結束碼必須是 0: {}", out.all());
    assert!(elapsed >= Duration::from_secs(3) && elapsed < Duration::from_secs(20), "{elapsed:?}");
    // 必須等的伺服器沒有在上限內完成：stderr 有一行，而且只有一行。
    assert_eq!(out.stderr.matches("startup timed out").count(), 1, "{}", out.stderr);
    assert!(out.stderr.contains("MCP server 'silent' startup timed out after 3000ms"), "{}", out.stderr);
    let first = out.requests.first().expect("first model request");
    assert!(!offers(first, "mcp__silent__echo"), "{}", out.all());
}
