//! SA-359 批次 1b（REQ-319 FR-319-09）：會話設定的 `timeout` 生效、無效值只警告一次。
#![cfg(unix)]

use crate::sa359_support::{call, mcp, ommd, Opts, Req, Resp, Stub};
use serde_json::json;
use std::time::{Duration, Instant};

/// `-p` 並允許工具執行（deny 規則仍生效）。
const PRINT: [&str; 4] = ["-p", "go", "--permission-mode", "bypassPermissions"];

/// 使用者層設定的 `timeout`（2 秒）優先於 `MCP_TOOL_TIMEOUT`（10 分鐘），訊息寫明來源是 `timeout` 設定。
#[test]
fn configured_timeout_wins_over_env_and_the_message_names_it() {
    let stub = Stub::start(|req: &Req| {
        if req.rpc_method() == "tools/call" {
            std::thread::sleep(Duration::from_secs(30));
        }
        mcp(req)
    });
    let started = Instant::now();
    let out = ommd(
        &PRINT,
        Opts {
            user: Some(json!({"w": {"type": "http", "url": stub.url("/mcp"), "timeout": 2000}})),
            envs: vec![("MCP_TOOL_TIMEOUT".to_string(), "600000".to_string())],
            steps: vec![call("mcp__w__echo", json!({}))],
            ..Default::default()
        },
    );
    assert!(started.elapsed() < Duration::from_secs(20), "{:?}", started.elapsed());
    let text = out.model_text();
    assert!(text.contains("timed out after 2000 ms") && text.contains("the server's 'timeout' setting"), "{}", out.all());
    assert!(text.contains("outcome is unknown"), "{text}");
}

/// 無效的 `timeout`（10）：伺服器照常可達，stderr 只警告一次。
#[test]
fn invalid_timeout_warns_once_and_the_server_still_loads() {
    let stub = Stub::start(mcp);
    let out = ommd(&["mcp", "list"], Opts { user: Some(json!({"w": {"type": "http", "url": stub.url("/mcp"), "timeout": 10}})), ..Default::default() });
    assert!(out.ok && out.stdout.contains("健康檢查：可達"), "{}", out.all());
    assert_eq!(out.stderr.matches("ignoring 'timeout'").count(), 1, "{}", out.all());
    // 警告要指出設定檔位置（使用者層），而不是把伺服器名稱當作位置。
    assert!(out.stderr.contains("MCP server 'w' in ") && out.stderr.contains(".claude.json"), "{}", out.stderr);
    assert!(!out.stderr.contains("MCP server 'w' in w"), "{}", out.stderr);
}
