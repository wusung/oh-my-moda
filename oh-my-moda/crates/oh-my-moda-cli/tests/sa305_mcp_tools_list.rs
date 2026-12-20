//! SA-305／REQ-287：`tools/list` 接線，MCP 工具以 `mcp__<server>__<tool>` 個別提供給模型。
//! AC-287-01～07、11、12、NFR-287-02／03（stub stdio server＋127.0.0.1 假端點）。
#![cfg(unix)]

mod sa305_support;

use sa305_support::{run, stub, text, tool_use};
use serde_json::{json, Value};
use std::time::Duration;

fn tools_env(tools: Value) -> String {
    tools.to_string()
}

#[test]
fn ac_287_01_each_tool_is_offered_with_its_description_and_schema() {
    let out = run(json!({"t": stub(json!({}))}), vec![text("SA305-DONE")], &[], &[], None);
    assert!(out.success, "stderr: {}", out.stderr);
    let names = out.tool_names(0);
    assert!(names.contains(&"mcp__t__echo".to_string()) && names.contains(&"mcp__t__slow".to_string()), "{names:?}");
    assert!(!names.contains(&"mcp".to_string()), "generic mcp tool must not be offered: {names:?}");
    let echo = out.tool(0, "mcp__t__echo");
    assert_eq!(echo["description"], json!("Echo the given text back"));
    assert_eq!(
        echo["input_schema"],
        json!({"type": "object", "properties": {"text": {"type": "string", "description": "text to echo"}}, "required": ["text"]})
    );
    assert_eq!(out.tool(0, "mcp__t__slow")["description"], json!("Pretend to work slowly"));
    // Lead OQ-2：resources 改以 CC 的兩個工具提供。
    assert!(names.contains(&"ListMcpResourcesTool".to_string()) && names.contains(&"ReadMcpResourceTool".to_string()));
}

#[test]
fn ac_287_02_call_goes_to_the_server_and_result_comes_back() {
    let out = run(
        json!({"t": stub(json!({}))}),
        vec![tool_use("mcp__t__echo", json!({"text": "hi"})), text("SA305-DONE")],
        &["--allowedTools", "mcp__t__echo"],
        &[],
        None,
    );
    assert!(out.success, "stderr: {}", out.stderr);
    assert_eq!(out.calls, vec![("t".to_string(), json!({"name": "echo", "arguments": {"text": "hi"}}))]);
    let results = out.tool_results(1);
    assert_eq!(results.len(), 1, "{results:?}");
    assert_ne!(results[0]["is_error"], json!(true), "{results:?}");
    assert!(results[0]["content"].to_string().contains("echo:"), "{results:?}");
}

#[test]
fn ac_287_03_names_are_normalized_and_calls_use_the_original_name() {
    let tools = json!([{"name": "get data", "description": "d", "inputSchema": {"type": "object"}}]);
    let out = run(
        json!({"my.srv": stub(json!({"STUB_TOOLS": tools_env(tools)}))}),
        vec![tool_use("mcp__my_srv__get_data", json!({})), text("SA305-DONE")],
        &["--allowedTools", "mcp__my_srv__get_data"],
        &[],
        None,
    );
    assert_eq!(out.mcp_names(0), vec!["mcp__my_srv__get_data"], "stderr: {}", out.stderr);
    assert_eq!(out.calls, vec![("my.srv".to_string(), json!({"name": "get data", "arguments": {}}))]);
}

#[test]
fn ac_287_04_paginated_tools_list_registers_every_page() {
    let tools = json!([
        {"name": "a", "inputSchema": {"type": "object"}},
        {"name": "b", "inputSchema": {"type": "object"}},
        {"name": "c", "inputSchema": {"type": "object"}}
    ]);
    let out = run(
        json!({"t": stub(json!({"STUB_TOOLS": tools_env(tools), "STUB_PAGE_SIZE": "2"}))}),
        vec![text("SA305-DONE")],
        &[],
        &[],
        None,
    );
    let mut names = out.mcp_names(0);
    names.sort();
    assert_eq!(names, vec!["mcp__t__a", "mcp__t__b", "mcp__t__c"], "stderr: {}", out.stderr);
    // FR-287-03：缺 description 時為空字串。
    assert_eq!(out.tool(0, "mcp__t__a")["description"], json!(""));
}

#[test]
fn ac_287_05_failed_server_is_skipped_and_the_run_continues() {
    let out = run(
        json!({"bad": {"command": "/nonexistent/sa305-no-such-command"}, "t": stub(json!({}))}),
        vec![text("SA305-DONE")],
        &[],
        &[],
        None,
    );
    assert!(out.success && out.code == Some(0), "stderr: {}", out.stderr);
    let names = out.mcp_names(0);
    assert!(!names.is_empty() && names.iter().all(|n| n.starts_with("mcp__t__")), "{names:?}");
    assert!(out.stderr.contains("MCP server \"bad\" failed") && out.stderr.contains("sa305-no-such-command"), "stderr: {}", out.stderr);
    assert!(out.stdout.contains("SA305-DONE") && !out.stdout.contains("bad"), "stdout: {}", out.stdout);
}

#[test]
fn ac_287_06_tools_list_error_registers_nothing_and_is_reported() {
    let servers = json!({"t": stub(json!({"STUB_LIST": "error"}))});
    let out = run(servers.clone(), vec![text("SA305-DONE")], &[], &[], None);
    assert!(out.success, "stderr: {}", out.stderr);
    assert!(out.mcp_names(0).is_empty(), "{:?}", out.mcp_names(0));
    assert!(!out.tool_names(0).contains(&"ListMcpResourcesTool".to_string()), "no server connected");
    assert!(out.stderr.contains("MCP server \"t\" failed") && out.stderr.contains("stub tools/list exploded"), "stderr: {}", out.stderr);
    let debug = run(servers, vec![text("SA305-DONE")], &[], &[("OMMD_DEBUG", "1")], None);
    assert!(debug.stderr.contains("ommd: debug: MCP server \"t\"") && debug.stderr.contains("-32042"), "stderr: {}", debug.stderr);
    assert!(!debug.stdout.contains("-32042"), "stdout: {}", debug.stdout);
}

/// FR-287-06 × REQ-016：`--debug=mcp` 也輸出完整細節（類別 `mcp`）。
#[test]
fn ac_287_06_debug_flag_mcp_category_writes_detail() {
    let servers = json!({"t": stub(json!({"STUB_LIST": "error"}))});
    let out = run(servers, vec![text("SA305-DONE")], &["--debug=mcp"], &[], None);
    assert!(out.success, "stderr: {}", out.stderr);
    assert!(out.stderr.contains("[DEBUG] [mcp] MCP server \"t\": command=") && out.stderr.contains("-32042"), "stderr: {}", out.stderr);
    assert!(!out.stdout.contains("-32042"), "stdout: {}", out.stdout);
}

#[test]
fn ac_287_07_tools_list_timeout_gives_up_after_mcp_timeout() {
    let out = run(json!({"t": stub(json!({"STUB_LIST": "hang"}))}), vec![text("SA305-DONE")], &[], &[("MCP_TIMEOUT", "1000")], None);
    assert!(out.success, "stderr: {}", out.stderr);
    assert!(out.mcp_names(0).is_empty());
    assert!(out.stderr.contains("MCP server \"t\" failed") && out.stderr.contains("timed out after 1000 ms"), "stderr: {}", out.stderr);
    assert!(out.elapsed < Duration::from_secs(8), "gave up after {:?}", out.elapsed);
}

#[test]
fn ac_287_11_name_conflicts_drop_both_tools() {
    let tools = json!([
        {"name": "a.b", "inputSchema": {"type": "object"}},
        {"name": "a_b", "inputSchema": {"type": "object"}},
        {"name": "ok", "inputSchema": {"type": "object"}}
    ]);
    let out = run(json!({"t": stub(json!({"STUB_TOOLS": tools_env(tools)}))}), vec![text("SA305-DONE")], &[], &[], None);
    assert_eq!(out.mcp_names(0), vec!["mcp__t__ok"], "stderr: {}", out.stderr);
    assert!(out.stderr.contains("conflict") && out.stderr.contains("\"a.b\"") && out.stderr.contains("\"a_b\""), "stderr: {}", out.stderr);
}

#[test]
fn ac_287_12_list_changed_refreshes_the_tools() {
    let out = run(
        json!({"t": stub(json!({"STUB_LIST_CHANGED": "1"}))}),
        vec![tool_use("mcp__t__echo", json!({"text": "hi"})), text("SA305-DONE")],
        &["--allowedTools", "mcp__t__*"],
        &[],
        None,
    );
    assert!(out.success, "stderr: {}", out.stderr);
    assert!(!out.mcp_names(0).contains(&"mcp__t__extra".to_string()));
    assert!(out.mcp_names(1).contains(&"mcp__t__extra".to_string()), "{:?}", out.mcp_names(1));
}

#[test]
fn nfr_287_03_names_over_the_messages_api_limit_are_not_registered() {
    let long = "x".repeat(121); // mcp__t__ + 121 = 129 > 128
    let fits = "y".repeat(120); // 128
    let tools = json!([{"name": long, "inputSchema": {"type": "object"}}, {"name": fits, "inputSchema": {"type": "object"}}]);
    let out = run(json!({"t": stub(json!({"STUB_TOOLS": tools_env(tools)}))}), vec![text("SA305-DONE")], &[], &[], None);
    assert_eq!(out.mcp_names(0), vec![format!("mcp__t__{fits}")], "stderr: {}", out.stderr);
    assert!(out.stderr.contains(&long) && out.stderr.contains("129") && out.stderr.contains("128"), "stderr: {}", out.stderr);
}

#[test]
fn nfr_287_02_servers_start_in_parallel() {
    let servers = json!({
        "s1": stub(json!({"STUB_INIT_DELAY": "2"})),
        "s2": stub(json!({"STUB_INIT_DELAY": "2"})),
        "s3": stub(json!({"STUB_INIT_DELAY": "2"}))
    });
    let out = run(servers, vec![text("SA305-DONE")], &[], &[], None);
    assert_eq!(out.mcp_names(0).len(), 6, "stderr: {}", out.stderr);
    // 依序啟動至少 6 秒；平行約 2 秒（含 ommd 與 python 啟動）。
    assert!(out.elapsed < Duration::from_millis(4500), "startup took {:?}", out.elapsed);
}
