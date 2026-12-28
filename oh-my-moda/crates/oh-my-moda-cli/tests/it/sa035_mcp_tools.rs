//! SA-035 P2：主會話代理的 `tools`／`disallowedTools` 同時限制 MCP 工具。
//! 檢查兩處：stream-json `system/init` 的 `tools`，以及送往模型的每一次請求（含工具呼叫之後）。
//! 使用真的 stdio MCP 伺服器 `a`（工具 `mcp__a__echo`），沿用 sa351_support 的 Sandbox。

use crate::sa351_support::{server, Sandbox};
use serde_json::{json, Value};

/// 第一行 JSON 為 `system/init`；回傳其 `tools` 陣列（字串）。
fn init_tools(stdout: &str) -> Vec<String> {
    let line = stdout
        .lines()
        .find(|l| l.trim_start().starts_with('{'))
        .unwrap_or_else(|| panic!("init event not found: {stdout}"));
    let init: Value = serde_json::from_str(line).expect("init must be JSON");
    init["tools"]
        .as_array()
        .map(|a| a.iter().filter_map(|t| t.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// 請求的 `tools` 名稱（字串）。
fn request_tools(request: &Value) -> Vec<String> {
    request["tools"]
        .as_array()
        .map(|a| a.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

/// 任何 MCP 相關工具（`mcp__…` 工具與 MCP 資源工具）。
fn has_mcp(names: &[String]) -> bool {
    names.iter().any(|n| n.to_lowercase().contains("mcp"))
}

/// 執行一次主會話代理；模型先呼叫 `mcp__a__echo`，再回覆 DONE（共兩次請求）。
fn run_agent(agents: &str) -> (Vec<String>, Vec<Value>) {
    let sb = Sandbox::new(&[("a", server("Use A."))], &[("mcp__a__echo", json!({}))]);
    sb.print(&["--output-format", "stream-json", "--agents", agents, "--agent", "reviewer"]);
    let init = init_tools(&std::fs::read_to_string(sb.path("stdout")).unwrap());
    (init, sb.requests())
}

/// P2(1)：`tools: ["Read"]` → init 與兩次請求都沒有任何 MCP 工具（含資源工具）。
#[test]
fn p2_tools_without_mcp_blocks_all_mcp() {
    let (init, requests) = run_agent(r#"{"reviewer":{"description":"d","prompt":"P","tools":["Read"]}}"#);
    assert!(!has_mcp(&init), "init 不應有 MCP 工具: {init:?}");
    assert_eq!(requests.len(), 2, "應有工具呼叫後的第二次請求: {requests:#?}");
    for (i, r) in requests.iter().enumerate() {
        let names = request_tools(r);
        assert!(!has_mcp(&names), "第 {} 次請求不應有 MCP 工具: {names:?}", i + 1);
    }
}

/// P2(2)：`tools: ["Read","mcp__a__echo"]` → init 與兩次請求都只多 `mcp__a__echo`。
#[test]
fn p2_tools_allowlist_keeps_named_mcp_only() {
    let (init, requests) = run_agent(r#"{"reviewer":{"description":"d","prompt":"P","tools":["Read","mcp__a__echo"]}}"#);
    let mcp_init: Vec<&String> = init.iter().filter(|n| n.to_lowercase().contains("mcp")).collect();
    assert_eq!(mcp_init, vec!["mcp__a__echo"], "init 的 MCP 工具: {init:?}");
    assert_eq!(requests.len(), 2, "{requests:#?}");
    for (i, r) in requests.iter().enumerate() {
        let mcp: Vec<String> = request_tools(r).into_iter().filter(|n| n.to_lowercase().contains("mcp")).collect();
        assert_eq!(mcp, vec!["mcp__a__echo"], "第 {} 次請求的 MCP 工具", i + 1);
    }
}

/// P2(3)：`disallowedTools: ["mcp__a__echo"]` → init 與兩次請求都沒有它，其他內建工具仍在。
#[test]
fn p2_disallowed_mcp_removed_others_kept() {
    let (init, requests) = run_agent(r#"{"reviewer":{"description":"d","prompt":"P","disallowedTools":["mcp__a__echo"]}}"#);
    assert!(!init.iter().any(|n| n == "mcp__a__echo"), "init 不應有被禁用的工具: {init:?}");
    assert!(init.iter().any(|n| n == "bash"), "其他工具應仍在: {init:?}");
    assert_eq!(requests.len(), 2, "{requests:#?}");
    for (i, r) in requests.iter().enumerate() {
        let names = request_tools(r);
        assert!(!names.iter().any(|n| n == "mcp__a__echo"), "第 {} 次請求不應有被禁用的工具: {names:?}", i + 1);
        assert!(names.iter().any(|n| n == "bash"), "第 {} 次請求其他工具應仍在: {names:?}", i + 1);
    }
}
