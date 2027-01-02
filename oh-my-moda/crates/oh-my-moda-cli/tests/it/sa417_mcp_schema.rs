//! SA-417 / REQ-287 FR-287-12～15、AC-287-14～17：不合規的 MCP input schema
//! 不讓整個模型請求失敗。壞工具被排除，同伺服器的其他工具照常。
//!
//! 沿用 `sa305_support` 的 `ommd -p go` 與腳本化模型端點；每個斷言都有只差一個條件的對照。
#![cfg(unix)]

use crate::sa305_support::{run, stub, Run};
use serde_json::json;
use serde_json::Value;

const BYPASS: [&str; 2] = ["--permission-mode", "bypassPermissions"];

/// server "t" 的一頁工具，並為各工具指定自訂 inputSchema（STUB_SCHEMAS）。
/// 經 `stub()` 包成完整的 MCP 伺服器項目（command + args + env）。
fn server(pages: &str, schemas: Value) -> Value {
    stub(json!({"STUB_PAGES": pages, "STUB_SCHEMAS": schemas.to_string()}))
}

/// 第一個請求中 `mcp__<server>__<tool>` 的 `input_schema`。
fn tool_schema(tools: &[Value], server: &str, tool: &str) -> Value {
    let name = format!("mcp__{server}__{tool}");
    tools
        .iter()
        .find(|t| t["name"] == name)
        .expect(&format!("找不到工具 {name}"))
        .get("input_schema")
        .cloned()
        .unwrap_or(Value::Null)
}

/// 第一個請求的系統提示（含 `# Unavailable MCP Tools` 段，如有）。
fn system_text(r: &Run) -> String {
    r.requests
        .first()
        .and_then(|req| req.get("system").and_then(Value::as_str))
        .unwrap_or("")
        .to_string()
}

/// 正常工具的預設 schema（與 stub 的預設值一致）。
fn normal() -> Value {
    json!({"type": "object", "properties": {"text": {"type": "string"}}})
}

/// AC-287-14：根層 anyOf／oneOf／allOf 被攤平，不出現在請求，屬性齊全、有前置句。
/// 對照：內層 anyOf 逐字不變。
#[test]
fn ac14_root_combinators_are_flattened() {
    let schemas = json!({
        "any": {"type": "object", "anyOf": [{"properties": {"a": {"type": "string"}}, "required": ["a"]}, {"properties": {"b": {"type": "integer"}}, "required": ["b"]}]},
        "one": {"type": "object", "oneOf": [{"properties": {"x": {"type": "string"}}}, {"properties": {"y": {"type": "integer"}}}]},
        "all": {"type": "object", "allOf": [{"properties": {"p": {"type": "string"}}}, {"properties": {"q": {"type": "integer"}}}]},
    });
    let r = run(&[("t", server(r#"[["any","one","all"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    let tools = r.requests[0]["tools"].as_array().unwrap();
    for name in ["any", "one", "all"] {
        let s = tool_schema(tools, "t", name);
        let obj = s.as_object().unwrap();
        assert!(!obj.contains_key("anyOf"), "{name} 仍有 anyOf: {s}");
        assert!(!obj.contains_key("oneOf"), "{name} 仍有 oneOf: {s}");
        assert!(!obj.contains_key("allOf"), "{name} 仍有 allOf: {s}");
        assert!(obj.get("properties").is_some(), "{name} 無 properties: {s}");
        assert_eq!(obj.get("additionalProperties"), Some(&Value::Bool(true)), "{name}: {s}");
        assert!(obj.get("description").and_then(Value::as_str).unwrap_or("").starts_with("Input constraint"), "{name}: {s}");
    }
}

/// AC-287-14 對照：內層 anyOf 逐字不變，不被攤平。
#[test]
fn ac14_inner_any_of_unchanged() {
    let inner = json!({"anyOf": [{"type": "string"}, {"type": "integer"}]});
    let schemas = json!({"inner": {"type": "object", "properties": {"n": inner.clone()}}});
    let r = run(&[("t", server(r#"[["inner"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    let s = tool_schema(&r.requests[0]["tools"].as_array().unwrap(), "t", "inner");
    assert_eq!(s["properties"]["n"], inner);
    assert!(!s.as_object().unwrap().contains_key("anyOf"));
}

/// AC-287-15：根沒有 type: object 的 anyOf 不送；加 type: object 才送。
#[test]
fn ac15_root_without_type_object_not_sent() {
    let bad = json!({"anyOf": [{"properties": {"a": {"type": "string"}}}, {"properties": {"b": {"type": "integer"}}}]});
    let schemas = json!({"bad": bad, "good": normal()});
    let r = run(&[("t", server(r#"[["bad","good"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert!(!r.mcp_tools(0).iter().any(|n| n.ends_with("__bad")), "bad 工具不應出現: {:?}", r.mcp_tools(0));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__good")), "good 工具應出現: {:?}", r.mcp_tools(0));
}

/// AC-287-15 對照：根 type: object 的 anyOf 送出。
#[test]
fn ac15_root_type_object_sent() {
    let schemas = json!({"ok": {"type": "object", "anyOf": [{"properties": {"a": {"type": "string"}}}]}, "good": normal()});
    let r = run(&[("t", server(r#"[["ok","good"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__ok")), "ok 工具應出現: {:?}", r.mcp_tools(0));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__good")), "good 工具應出現: {:?}", r.mcp_tools(0));
}

/// AC-287-15：根 type: string 不送；object 送。
#[test]
fn ac15_root_type_string_not_sent() {
    let schemas = json!({"bad": {"type": "string", "properties": {}}, "good": normal()});
    let r = run(&[("t", server(r#"[["bad","good"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert!(!r.mcp_tools(0).iter().any(|n| n.ends_with("__bad")), "bad 工具不應出現: {:?}", r.mcp_tools(0));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__good")), "good 工具應出現: {:?}", r.mcp_tools(0));
}

/// AC-287-15：屬性名 `bad key!` 不送；`good_key` 送。
#[test]
fn ac15_bad_property_name_not_sent() {
    let schemas = json!({
        "bad": {"type": "object", "properties": {"bad key!": {"type": "string"}}},
        "good": {"type": "object", "properties": {"good_key": {"type": "string"}}},
    });
    let r = run(&[("t", server(r#"[["bad","good"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert!(!r.mcp_tools(0).iter().any(|n| n.ends_with("__bad")), "bad 工具不應出現: {:?}", r.mcp_tools(0));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__good")), "good 工具應出現: {:?}", r.mcp_tools(0));
}

/// AC-287-15：65 字元屬性名不送；64 字元送。
#[test]
fn ac15_property_name_length_limit() {
    let long = "k".repeat(65);
    let ok64 = "k".repeat(64);
    let schemas = json!({
        "bad": {"type": "object", "properties": {long: {"type": "string"}}},
        "good": {"type": "object", "properties": {ok64: {"type": "string"}}},
    });
    let r = run(&[("t", server(r#"[["bad","good"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert!(!r.mcp_tools(0).iter().any(|n| n.ends_with("__bad")), "bad 工具不應出現: {:?}", r.mcp_tools(0));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__good")), "good 工具應出現: {:?}", r.mcp_tools(0));
}

/// AC-287-15：`type: "strin"` 不送；同一工具加 draft-07 `$schema` 才送。
#[test]
fn ac15_invalid_type_not_sent() {
    let bad = json!({"type": "strin"});
    let draft = json!({"type": "strin", "$schema": "http://json-schema.org/draft-07/schema#"});
    let schemas = json!({"bad": bad, "draft": draft, "good": normal()});
    let r = run(&[("t", server(r#"[["bad","draft","good"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert!(!r.mcp_tools(0).iter().any(|n| n.ends_with("__bad")), "bad 工具不應出現: {:?}", r.mcp_tools(0));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__draft")), "draft 工具應出現: {:?}", r.mcp_tools(0));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__good")), "good 工具應出現: {:?}", r.mcp_tools(0));
}

/// AC-287-16：有排除時 stderr 每工具一行、系統提示含排除段；全部合規時兩者皆無。
#[test]
fn ac16_exclusion_stderr_and_system_section() {
    let schemas = json!({
        "bad": {"type": "string"},
        "good": normal(),
    });
    let r = run(&[("t", server(r#"[["bad","good"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    // stderr 每個被排除工具一行。
    let exclusion_lines: Vec<&str> = r
        .stderr
        .lines()
        .filter(|l| l.contains("MCP server") && l.contains("tool 'bad'"))
        .collect();
    assert!(!exclusion_lines.is_empty(), "stderr 應有排除訊息: {}", r.stderr);
    // 系統提示含 # Unavailable MCP Tools。
    assert!(system_text(&r).contains("# Unavailable MCP Tools"), "系統：{}", system_text(&r));
    assert!(system_text(&r).contains("bad"), "系統提示應列出 bad: {}", system_text(&r));
}

/// AC-287-16 對照：全部合規時 stderr 無排除訊息、系統提示無排除段。
#[test]
fn ac16_fully_compliant_no_exclusion_messages() {
    let schemas = json!({"good": normal(), "also": normal()});
    let r = run(&[("t", server(r#"[["good","also"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert!(!r.stderr.contains("not registered"), "stderr 不應有排除訊息: {}", r.stderr);
    assert!(!system_text(&r).contains("# Unavailable MCP Tools"), "系統：{}", system_text(&r));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__good")));
    assert!(r.mcp_tools(0).iter().any(|n| n.ends_with("__also")));
}

/// D1：anyOf/oneOf 兩分支 required 不同 → []；都要 a → ["a"]。
#[test]
fn d1_required_intersection() {
    let diff = json!({
        "type": "object",
        "anyOf": [
            {"properties": {"a": {"type": "string"}}, "required": ["a"]},
            {"properties": {"b": {"type": "integer"}}, "required": ["b"]},
        ]
    });
    let same = json!({
        "type": "object",
        "anyOf": [
            {"properties": {"a": {"type": "string"}}, "required": ["a"]},
            {"properties": {"b": {"type": "integer"}}, "required": ["a"]},
        ]
    });
    let schemas = json!({"diff": diff, "same": same});
    let r = run(&[("t", server(r#"[["diff","same"]]"#, schemas))], &[], &[]);
    assert!(r.ok, "{}", r.stderr);
    assert_eq!(tool_schema(&r.requests[0]["tools"].as_array().unwrap(), "t", "diff")["required"], json!([]));
    assert_eq!(tool_schema(&r.requests[0]["tools"].as_array().unwrap(), "t", "same")["required"], json!(["a"]));
}

/// AC-287-17：模型呼叫攤平後的工具，server 收到的 arguments 與模型給的相同。
#[test]
fn ac17_flattened_call_passes_arguments_through() {
    let schemas = json!({
        "echo": {"type": "object", "anyOf": [{"properties": {"text": {"type": "string"}}}, {"properties": {"n": {"type": "integer"}}}]},
    });
    let calls = [("mcp__t__echo", json!({"text": "hello", "n": 3}))];
    let r = run(&[("t", server(r#"[["echo"]]"#, schemas))], &calls, &BYPASS);
    assert!(r.ok, "{}", r.stderr);
    let received = r.received("t", "tools/call");
    assert_eq!(received.len(), 1, "{}", r.stderr);
    assert_eq!(received[0]["params"], json!({"name": "echo", "arguments": {"text": "hello", "n": 3}}));
    assert!(r.tool_result(1).to_string().contains("called echo"));
}

/// D2：子代理請求不含壞工具（繼承父代理 MCP 工具），schema 合法時出現；且不收排除段。
#[test]
fn d2_subagent_excludes_bad_tool() {
    let schemas = json!({"bad": {"type": "string"}, "good": normal()});
    let input = json!({"description": "d", "prompt": "SA417-SUBAGENT", "subagent_type": "general-purpose"});
    let r = run(&[("t", server(r#"[["bad","good"]]"#, schemas))], &[("Agent", input)], &BYPASS);
    assert!(r.ok, "{}", r.stderr);
    let sub = r
        .requests
        .iter()
        .find(|req| req["messages"][0].to_string().contains("SA417-SUBAGENT"))
        .expect("應有一筆子代理請求");
    let sub_names: Vec<String> = sub["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .filter(|n| n.to_lowercase().contains("mcp"))
        .collect();
    assert!(!sub_names.iter().any(|n| n.ends_with("__bad")), "子代理不應含 bad 工具: {sub_names:?}");
    assert!(sub_names.iter().any(|n| n.ends_with("__good")), "子代理應含 good 工具: {sub_names:?}");
    let sub_system = sub.get("system").and_then(Value::as_str).unwrap_or("");
    assert!(!sub_system.contains("# Unavailable MCP Tools"), "子代理不應收排除段: {sub_system}");
}

/// FR-287-15：list_changed 新增好工具後回到清單；壞工具仍排除。
#[test]
fn fr15_list_changed_adds_good_keeps_bad_out() {
    let schemas = json!({
        "bad": {"type": "string"},
        "extra": normal(),
    });
    let calls = [("mcp__t__extra", json!({}))];
    let r = run(
        &[("t", stub(json!({"STUB_PAGES": r#"[["bad"]]"#, "STUB_SCHEMAS": schemas.to_string(), "STUB_CHANGE": "extra"})))],
        &calls,
        &["--permission-mode", "bypassPermissions"],
    );
    assert!(r.ok, "{}", r.stderr);
    // 第一個請求：bad 被排除，extra 尚未出現。
    assert!(!r.mcp_tools(0).iter().any(|n| n.ends_with("__bad")), "bad 不應出現: {:?}", r.mcp_tools(0));
    // 第二個請求（list_changed 後）：extra 出現。
    assert!(r.requests.len() >= 2, "應有第二筆請求: {:?}", r.requests.len());
    let second = r.requests[1]["tools"].as_array().unwrap();
    assert!(second.iter().any(|t| t["name"] == "mcp__t__extra"), "extra 應出現: {second:?}");
    assert!(!second.iter().any(|t| t["name"] == "mcp__t__bad"), "bad 應仍被排除: {second:?}");
}
