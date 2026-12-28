//! SA-315（REQ-294 AC-294-07）：MCP 工具結果過長時存檔或只留頭尾。
#![cfg(target_os = "linux")]

mod d196_support;

use d196_support::Case;
use serde_json::json;

const FAKE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../oh-my-moda-mcp/tests/fixtures/fake_mcp_server.py");

/// 模型呼叫 `t` 伺服器的 `tool`，回傳它收到的結果。
fn call(tool: &str, text: &str, declared: Option<&str>) -> String {
    let mut server = json!({"type": "stdio", "command": "python3", "args": ["-I", FAKE]});
    if let Some(chars) = declared {
        server["env"] = json!({"FAKE_MCP_MAX_RESULT_CHARS": chars});
    }
    let case = Case::new("bypassPermissions").call(&format!("mcp__t__{tool}"), json!({"text": text}));
    case.put("home/.claude.json", &json!({"mcpServers": {"t": server}}).to_string());
    case.run().result
}

#[test]
fn long_result_is_saved() {
    let result = call("echo", &"中".repeat(60_000), None);
    assert!(result.contains("Output too large") && result.contains("/tool-results/mcp__t__echo-"), "{result}");
    assert_eq!(result.matches('中').count(), 2_000);
    assert!(!result.contains(char::REPLACEMENT_CHARACTER));
}

#[test]
fn result_at_the_limit_is_sent_in_full() {
    assert_eq!(call("echo", &"z".repeat(50_000), None).matches('z').count(), 50_000);
}

#[test]
fn declared_size_raises_the_limit() {
    assert_eq!(call("echo", &"z".repeat(60_000), Some("200000")).matches('z').count(), 60_000);
}

#[test]
fn long_error_keeps_both_ends() {
    let result = call("fail", &"中".repeat(60_000), None);
    assert!(result.contains("[50000 characters truncated]"), "{result}");
    assert_eq!(result.matches('中').count(), 10_000);
    assert!(!result.contains("tool-results"));
}
