//! SA-420：互動模式按 Esc 中斷 stdio MCP 呼叫時，伺服器收到 `notifications/cancelled`。
//! 以伺服器收到的紀錄判斷。
#![cfg(unix)]

use crate::d214_support::stub::{Reply, Step, Stub};
use crate::d214_support::Term;
use crate::d217_support::{Sandbox, BAR, ESC, STEP};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const SERVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/logging_mcp_server.py");

fn wait_for(sb: &Sandbox, method: &str) -> Vec<Value> {
    let start = Instant::now();
    loop {
        let text = std::fs::read_to_string(sb.path("mcp.log")).unwrap_or_default();
        let messages = text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok());
        let found: Vec<Value> = messages.filter(|m| m["method"] == method).collect();
        if !found.is_empty() {
            return found;
        }
        assert!(start.elapsed() < STEP, "伺服器沒有收到 {method}：{text}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn sa420_escape_cancels_the_running_mcp_call() {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"allow": ["mcp__s__hang"]}}));
    let server = json!({"command": "python3", "args": ["-I", SERVER, sb.path("mcp.log")]});
    let config = sb.path("mcp.json");
    std::fs::write(&config, json!({"mcpServers": {"s": server}}).to_string()).unwrap();
    let call = json!({"type": "tool_use", "id": "t1", "name": "mcp__s__hang", "input": {}});
    let (_stub, port) = Stub::start(vec![Reply::Stream(vec![Step::Tool(call)])]);
    let mut term = Term::start(&sb, port, BAR.unwrap(), &["--mcp-config", config.to_str().unwrap()]);
    term.send("go\r");
    let calls = wait_for(&sb, "tools/call");
    term.send(ESC);
    let cancelled = wait_for(&sb, "notifications/cancelled");
    assert_eq!(cancelled.len(), 1, "{cancelled:?}");
    assert_eq!(cancelled[0]["params"]["requestId"], calls[0]["id"]);
}
