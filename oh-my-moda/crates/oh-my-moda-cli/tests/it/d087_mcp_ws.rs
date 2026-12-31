//! D-087：會話與健康檢查使用 WebSocket MCP 伺服器。
#![cfg(unix)]

use crate::sa359_support::{call, ommd, Opts, DONE};
use d087_support::{Mode, Seen, Stub};
use serde_json::json;

#[allow(dead_code)] // 有些項目只有 oh-my-moda-mcp 的測試使用
#[path = "../../../oh-my-moda-mcp/tests/it/d087_support.rs"]
mod d087_support;

/// `-p`：工具清單與伺服器說明進入模型請求，工具結果送回模型。
#[test]
fn d087_session_uses_a_websocket_server() {
    let stub = Stub::start(Mode::Normal);
    let out = ommd(
        &["-p", "go", "--permission-mode", "bypassPermissions"],
        Opts {
            mcp_config: Some(json!({"w": {"type": "ws", "url": stub.url(), "headers": {"X-Team": "blue"}}})),
            steps: vec![call("mcp__w__echo", json!({"text": "D087-RESULT"}))],
            ..Default::default()
        },
    );
    assert!(out.ok && out.stdout.contains(DONE), "{}", out.all());
    assert!(out.requests[0].to_string().contains("D087-INSTRUCTIONS"), "{}", out.requests[0]);
    let last = out.requests[1]["messages"].as_array().unwrap().last().unwrap();
    assert!(last["content"][0]["type"] == "tool_result" && last.to_string().contains("D087-RESULT"), "{last}");
    assert_eq!(stub.header("x-team"), ["blue"]);
    stub.wait("連線結束", |s| *s == Seen::Gone);
}

/// `mcp list`：連得上為可達；401 為需要登入。
#[test]
fn d087_health_check_connects() {
    let list = |stub: &Stub| {
        let user = Some(json!({"w": {"type": "ws", "url": stub.url()}}));
        ommd(&["mcp", "list"], Opts { user, ..Default::default() })
    };
    let stub = Stub::start(Mode::Normal);
    let out = list(&stub);
    assert!(out.ok && out.stdout.contains("健康檢查：可達"), "{}", out.all());
    assert_eq!(stub.methods(), ["initialize", "notifications/initialized"]);

    let out = list(&Stub::start(Mode::Raw("HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n")));
    assert!(out.stdout.contains("需要登入（HTTP 401）") && !out.stdout.contains("健康檢查：可達"), "{}", out.all());
}
