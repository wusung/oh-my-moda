//! D-333：`-p` 使用只支援 MCP 2026-07-28 的 HTTP 伺服器。
#![cfg(unix)]

use crate::sa359_support::{call, mcp, ommd, Opts, Req, Resp, Stub, DONE};
use serde_json::json;

/// 只支援新版：沒有 `initialize`，其餘與一般伺服器相同。
fn modern(req: &Req) -> Resp {
    match req.rpc_method().as_str() {
        "server/discover" => Resp::json(json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "result": {
            "supportedVersions": ["2026-07-28"], "capabilities": {"tools": {}}, "instructions": "D333-INSTRUCTIONS"
        }})),
        "initialize" => Resp::json(json!({"jsonrpc": "2.0", "id": req.rpc()["id"], "error": {"code": -32601, "message": "nope"}})),
        _ => mcp(req),
    }
}

/// 第二頁的工具可呼叫，結果與伺服器說明進入模型請求；全程沒有舊版握手。
#[test]
fn d333_modern_http_tool_result_reaches_the_model() {
    let stub = Stub::start(modern);
    let out = ommd(
        &["-p", "go", "--permission-mode", "bypassPermissions"],
        Opts {
            mcp_config: Some(json!({"w": {"type": "http", "url": stub.url("/mcp")}})),
            steps: vec![call("mcp__w__other", json!({}))],
            ..Default::default()
        },
    );
    assert!(out.ok && out.stdout.contains(DONE), "{}", out.all());
    assert!(out.requests[0].to_string().contains("D333-INSTRUCTIONS"), "伺服器說明應進入模型請求");
    let messages = out.requests[1]["messages"].to_string();
    assert!(messages.contains("tool_result") && messages.contains("second page"), "{messages}");

    assert_eq!(stub.count("initialize"), 0);
    let seen = stub.seen();
    let calls: Vec<_> = seen.iter().filter(|req| req.rpc_method() == "tools/call").collect();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].header("Mcp-Method"), Some("tools/call"));
    assert_eq!(calls[0].header("Mcp-Name"), Some("other"));
}
