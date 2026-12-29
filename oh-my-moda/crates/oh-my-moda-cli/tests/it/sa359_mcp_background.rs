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

/// 模型請求中是否含有工具名稱 `name`。
fn offers(request: &Value, name: &str) -> bool {
    request.to_string().contains(&format!("\"{name}\""))
}

/// 其他來源（使用者層設定）的伺服器延遲 3 秒：第一個模型請求在 2 秒後送出，不含工具；
/// 第一個請求之後的請求（`Bash sleep` 之後）含該工具，並能呼叫成功。
#[test]
fn late_server_tools_arrive_on_a_later_request_of_the_same_turn() {
    let stub = Stub::start(slow_initialize(3));
    let out = ommd(
        &PRINT,
        Opts {
            user: Some(json!({"late": {"type": "http", "url": stub.url("/mcp")}})),
            steps: vec![call("Bash", json!({"command": "sleep 4"})), call("mcp__late__echo", json!({}))],
            ..Default::default()
        },
    );
    assert!(out.ok, "{}", out.all());
    let first = out.requests.first().expect("first model request");
    assert!(!offers(first, "mcp__late__echo"), "第一個請求不得含尚未連上的工具: {}", out.all());
    let last = out.requests.last().expect("last model request");
    assert!(offers(last, "mcp__late__echo"), "連上後的請求必須含工具: {}", out.all());
    assert!(out.model_text().contains("hi"), "工具呼叫應成功: {}", out.all());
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
    let first = out.requests.first().expect("first model request");
    assert!(!offers(first, "mcp__silent__echo"), "{}", out.all());
}
