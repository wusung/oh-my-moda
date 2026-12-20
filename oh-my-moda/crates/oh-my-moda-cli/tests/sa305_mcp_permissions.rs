//! SA-305／REQ-287 FR-287-09／10：權限規則以 `mcp__<server>__<tool>` 全名比對（對標 CC）。
//! AC-287-08（deny 從 context 移除）、AC-287-09（allow 語意）、AC-287-10（參數級 deny）。
#![cfg(unix)]

mod sa305_support;

use sa305_support::{run, stub, text, tool_use, Out};
use serde_json::{json, Value};

fn with_settings(settings: Value) -> Out {
    run(json!({"t": stub(json!({}))}), vec![text("SA305-DONE")], &[], &[], Some(settings))
}

#[test]
fn ac_287_08_deny_rules_remove_tools_from_the_request() {
    let out = with_settings(json!({"permissions": {"deny": ["mcp__t__slow"]}}));
    let names = out.mcp_names(0);
    assert!(names.contains(&"mcp__t__echo".to_string()) && !names.contains(&"mcp__t__slow".to_string()), "{names:?} stderr: {}", out.stderr);
    for rule in ["mcp__t", "mcp__*"] {
        let out = with_settings(json!({"permissions": {"deny": [rule]}}));
        assert!(out.mcp_names(0).is_empty(), "deny {rule}: {:?} stderr: {}", out.mcp_names(0), out.stderr);
    }
}

/// `-p`（未指定 --permission-prompts：非互動預設拒絕）下模型呼叫 `mcp__t__echo`。
fn call_echo(text_arg: &str, extra: &[&str], settings: Value) -> Out {
    run(
        json!({"t": stub(json!({}))}),
        vec![tool_use("mcp__t__echo", json!({"text": text_arg})), text("SA305-DONE")],
        extra,
        &[],
        Some(settings),
    )
}

fn assert_refused(out: &Out, why: &str) {
    assert!(out.calls.is_empty(), "{why}: stub must not receive tools/call: {:?}", out.calls);
    let results = out.tool_results(1);
    assert_eq!(results.len(), 1, "{why}: {results:?}");
    assert_eq!(results[0]["is_error"], json!(true), "{why}: {results:?}");
}

#[test]
fn ac_287_09_allow_rules_follow_claude_code() {
    let out = call_echo("hi", &[], json!({"permissions": {"allow": ["mcp__t__*"]}}));
    assert_eq!(out.calls.len(), 1, "allow mcp__t__* must run without approval; stderr: {}", out.stderr);
    let out = call_echo("hi", &["--allowedTools", "mcp__t"], json!({}));
    assert_eq!(out.calls.len(), 1, "allow mcp__t (server level) must run; stderr: {}", out.stderr);
    assert_refused(&call_echo("hi", &[], json!({"permissions": {"allow": ["mcp__*"]}})), "allow mcp__*");
    assert_refused(&call_echo("hi", &[], json!({"permissions": {"allow": ["mcp__t__echo(text:hi)"]}})), "allow with specifier");
    assert_refused(&call_echo("hi", &[], json!({})), "no allow rule");
}

#[test]
fn ac_287_10_parameter_level_disallowed_tools_rule() {
    let deny = ["--disallowedTools", "mcp__t__echo(text:secret*)", "--allowedTools", "mcp__t__*"];
    let out = call_echo("secret1", &deny, json!({}));
    assert!(out.mcp_names(0).contains(&"mcp__t__echo".to_string()), "parameter-level deny keeps the tool offered");
    assert_refused(&out, "secret1");
    assert!(out.tool_results(1)[0]["content"].to_string().contains("mcp__t__echo(text:secret*)"), "{:?}", out.tool_results(1));
    let out = call_echo("ok", &deny, json!({}));
    assert_eq!(out.calls, vec![("t".to_string(), json!({"name": "echo", "arguments": {"text": "ok"}}))], "stderr: {}", out.stderr);
}
