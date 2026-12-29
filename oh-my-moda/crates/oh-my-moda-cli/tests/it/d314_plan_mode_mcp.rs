//! D-314（REQ-203）：plan 模式的 MCP 工具判定。`readOnlyHint: true` 照一般權限規則；其他一律不執行。
#![cfg(target_os = "linux")]

use crate::sa305_support::{run, stub, Run};
use serde_json::{json, Value};

const REFUSED: &str = "Cannot call mcp__t__x while in plan mode.";

/// 模型呼叫一次 `mcp__t__x`；`hints` 是伺服器宣告的 `readOnlyHint`。
fn call(hints: Value, args: &[&str]) -> Run {
    let env = json!({"STUB_PAGES": r#"[["x"]]"#, "STUB_READONLY": hints.to_string()});
    let r = run(&[("t", stub(env))], &[("mcp__t__x", json!({"text": "hi"}))], args);
    assert!(r.ok && r.requests.len() == 2, "{}", r.stderr);
    r
}

fn calls(r: &Run) -> usize {
    r.received("t", "tools/call").len()
}

/// `false`、沒有宣告、不是布林值：allow 也不能略過；對照組 default＋allow 會執行。
#[test]
fn d314_mcp_tools_that_may_write_are_refused_even_with_allow() {
    for hints in [json!({}), json!({"x": false}), json!({"x": "true"})] {
        let r = call(hints.clone(), &["--permission-mode", "plan", "--allowedTools", "mcp__t__x"]);
        let result = r.tool_result(1);
        assert_eq!(calls(&r), 0, "{hints}：伺服器不得收到呼叫");
        assert_eq!(result["is_error"], json!(true), "{hints}：{result}");
        assert!(result.to_string().contains(REFUSED), "{hints}：{result}");
        let r = call(hints.clone(), &["--permission-mode", "default", "--allowedTools", "mcp__t__x"]);
        assert_eq!(calls(&r), 1, "{hints}：對照組應執行：{}", r.tool_result(1));
    }
}

/// `readOnlyHint: true`：有 allow 就執行；沒有規則時 `-p` 以一般的權限訊息拒絕。
#[test]
fn d314_readonly_mcp_tools_follow_the_rules() {
    let hints = json!({"x": true});
    let r = call(hints.clone(), &["--permission-mode", "plan", "--allowedTools", "mcp__t__x"]);
    assert_eq!(calls(&r), 1, "{}", r.tool_result(1));
    assert!(r.tool_result(1).to_string().contains("called x"), "{}", r.tool_result(1));
    let r = call(hints, &["--permission-mode", "plan"]);
    let result = r.tool_result(1);
    assert_eq!(calls(&r), 0, "沒有規則時不得執行");
    assert_eq!(result["is_error"], json!(true), "{result}");
    assert!(!result.to_string().contains("while in plan mode"), "應是一般的權限拒絕：{result}");
}

/// 兩個 MCP 資源工具只讀取：plan 模式＋allow 會執行。
#[test]
fn d314_mcp_resource_tools_run_in_plan_mode() {
    let cases = [
        ("ListMcpResourcesTool", json!({"server": "t"}), "mem://one"),
        ("ReadMcpResourceTool", json!({"server": "t", "uri": "mem://one"}), "RES-BODY"),
    ];
    for (name, input, expected) in cases {
        let r = run(&[("t", stub(json!({})))], &[(name, input)], &["--permission-mode", "plan", "--allowedTools", name]);
        assert!(r.ok && r.requests.len() == 2, "{name}：{}", r.stderr);
        let result = r.tool_result(1);
        assert!(result.to_string().contains(expected) && result["is_error"] != json!(true), "{name}：{result}");
    }
}
