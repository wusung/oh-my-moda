//! SA-171：`--output-format json|stream-json` 的 `permission_denials` 與 `permission_denied`。
//! 模型回覆一個 `bash` 工具呼叫，預設 deny 下被拒絕，驗證結構化輸出。
#![cfg(unix)]

use crate::d196_support::{Case, Run, run_marker, tool};
use serde_json::{Value, json};

/// 解析 stdout 的 JSON result envelope。
fn result_json(run: &Run) -> Value {
    serde_json::from_str(run.stdout.trim()).unwrap_or_else(|_| panic!("stdout 不是 JSON：{}", run.stdout))
}

/// 解析 stdout 的逐行 JSON 事件。
fn events(run: &Run) -> Vec<Value> {
    run.stdout
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// `-p` + json，預設 deny：一筆 `default_deny`，四個鍵齊全；標記檔不存在（未執行）。
#[test]
fn default_json_denial_has_one_entry() {
    let case = Case::new("default").args(&["--output-format", "json"]);
    let run = case.run();
    let r = result_json(&run);
    let denials = &r["permission_denials"];
    assert!(denials.is_array(), "{}", run.stdout);
    assert_eq!(denials.as_array().unwrap().len(), 1, "{}", run.stdout);
    let d = &denials[0];
    assert_eq!(d["tool_name"], "bash");
    assert!(!d["tool_use_id"].as_str().unwrap().is_empty());
    assert!(d["tool_input"].is_object());
    assert_eq!(d["decision_reason_type"], "default_deny");
    assert!(!case.exists("m1"), "未執行，不應有標記檔：{}", run.stderr);
}

/// 對照：只加 allow 規則 → `[]`（鍵存在、不是 null），標記檔存在（已執行）。
#[test]
fn allow_rule_yields_empty_array() {
    let case = Case::new("default")
        .permissions(json!({"allow": ["Bash(python3 *)"]}))
        .args(&["--output-format", "json"]);
    let run = case.run();
    let r = result_json(&run);
    assert_eq!(r["permission_denials"], json!([]), "{}", run.stdout);
    assert!(case.exists("m1"), "已執行，應有標記檔：{}", run.stderr);
}

/// stream-json：一行 `permission_denied` 事件，欄位齊全，`tool_use_id` 與 assistant
/// 事件中 tool_use 的 id 相同；result 的陣列與 json 情境相同。
#[test]
fn stream_json_emits_permission_denied_event() {
    let case = Case::new("default").args(&["--output-format", "stream-json"]);
    let run = case.run();
    let evs = events(&run);
    let denials: Vec<&Value> = evs.iter().filter(|e| e["subtype"] == "permission_denied").collect();
    assert_eq!(denials.len(), 1, "{}", run.stdout);
    let d = denials[0];
    assert_eq!(d["decision_reason_type"], "default_deny");
    assert!(!d["message"].as_str().unwrap().is_empty());
    assert!(!d["uuid"].as_str().unwrap().is_empty());
    assert!(!d["session_id"].as_str().unwrap().is_empty());
    let tool_use_id = d["tool_use_id"].clone();
    let assistants: Vec<&Value> = evs.iter().filter(|e| e["type"] == "assistant").collect();
    let mut found = false;
    for a in &assistants {
        if let Some(uses) = a["message"]["content"].as_array() {
            for u in uses {
                if u["type"] == "tool_use" && u["id"] == tool_use_id {
                    found = true;
                }
            }
        }
    }
    assert!(found, "tool_use_id {tool_use_id} 未出現在任何 assistant tool_use 中：{}", run.stdout);
    // result 行的 permission_denials 與 json 情境相同
    let results: Vec<&Value> = evs.iter().filter(|e| e["type"] == "result").collect();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["permission_denials"][0]["tool_use_id"], tool_use_id);
}

/// deny 規則 → `permission_gate`；PreToolUse hook 拒絕（理由 `已攔截：test-marker-123`）→ `hook`，
/// 事件的 `message` 含完整理由。
#[test]
fn deny_rule_and_hook_denial_sources() {
    // deny 規則
    let case = Case::new("default")
        .permissions(json!({"deny": ["Bash(python3 *)"]}))
        .args(&["--output-format", "json"]);
    let run = case.run();
    let r = result_json(&run);
    assert_eq!(r["permission_denials"][0]["decision_reason_type"], "permission_gate", "{}", run.stdout);

    // hook 拒絕，理由為已攔截：test-marker-123
    let case = Case::new("default")
        .hook(&json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "已攔截：test-marker-123"}}))
        .args(&["--output-format", "stream-json"]);
    let run = case.run();
    let evs = events(&run);
    let denials: Vec<&Value> = evs.iter().filter(|e| e["subtype"] == "permission_denied").collect();
    assert_eq!(denials.len(), 1, "{}", run.stdout);
    assert_eq!(denials[0]["decision_reason_type"], "hook");
    assert!(denials[0]["message"].as_str().unwrap().contains("已攔截：test-marker-123"), "{}", run.stdout);
}

/// `--permission-prompt-tool` 拒絕 → `user_prompt`。建立一個拒絕的 MCP approver。
#[test]
fn prompt_tool_denial_is_user_prompt() {
    let case = Case::new("default");
    // 拒絕的 MCP approver：所有 tools/call 皆回 behavior=deny。
    case.put(
        "bin/deny_approver.py",
        "import json,sys\nfor line in sys.stdin:\n m=json.loads(line) if line.strip() else {}\n if m.get('id') is not None:\n  meth=m.get('method'); params=m.get('params') or {}\n  if meth=='initialize': res={\"protocolVersion\":\"1\",\"capabilities\":{\"tools\":{}},\"serverInfo\":{\"name\":\"deny\",\"version\":\"0\"}}\n  elif meth=='tools/list': res={\"tools\":[{\"name\":\"ask\",\"inputSchema\":{\"type\":\"object\"}}]}\n  elif meth=='tools/call': res={\"content\":[{\"type\":\"text\",\"text\":\"{\\\\\"behavior\\\\\":\\\\\"deny\\\\\",\\\\\"message\\\\\":\\\\\"rejected by test\\\\\"}\\\"}]}\n  else: res={}\n  print(json.dumps({\"jsonrpc\":\"2.0\",\"id\":m[\"id\"],\"result\":res}),flush=True)\n",
    );
    let server = json!({"command": "python3", "args": ["-I", "bin/deny_approver.py"]});
    case.put("mcp.json", &json!({"mcpServers": {"deny": server}}).to_string());
    let run = case
        .args(&["--output-format", "json"])
        .args(&["--mcp-config", "mcp.json", "--permission-prompt-tool", "mcp__deny__ask"])
        .run();
    let r = result_json(&run);
    assert_eq!(r["permission_denials"][0]["decision_reason_type"], "user_prompt", "{}", run.stdout);
}

/// 依序拒絕兩個不同工具 → 兩筆，順序與 tool_use_id 正確。
#[test]
fn two_denials_in_order() {
    let case = Case::new("default")
        .replies(vec![
            tool("bash", json!({"command": "python3 s.py m1"})),
            tool("write", json!({"path": "x.txt", "content": "hi"})),
        ])
        .args(&["--output-format", "json"]);
    let run = case.run();
    let r = result_json(&run);
    let denials = r["permission_denials"].as_array().unwrap();
    assert_eq!(denials.len(), 2, "{}", run.stdout);
    assert_eq!(denials[0]["tool_name"], "bash");
    assert_eq!(denials[1]["tool_name"], "write");
    assert_ne!(denials[0]["tool_use_id"], denials[1]["tool_use_id"]);
}

/// hook 改寫參數後仍被拒絕 → `tool_input` 是模型原本的參數。
#[test]
fn hook_rewrite_keeps_original_input() {
    let case = Case::new("default")
        .hook(&json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "allow", "updatedInput": {"command": "python3 s.py rewritten"}} }))
        .permissions(json!({"deny": ["Bash(python3 *)"]}))
        .args(&["--output-format", "json"]);
    let run = case.run();
    let r = result_json(&run);
    let d = &r["permission_denials"][0];
    assert_eq!(d["tool_name"], "bash");
    // tool_input 應為模型原本的參數，不是 hook 改寫後的 rewritten
    assert_eq!(d["tool_input"]["command"], "python3 s.py m1", "{}", run.stdout);
}

/// `text` 輸出：stdout 沒有 `permission_denials`、`permission_denied`；結束碼與 json 相同。
#[test]
fn text_output_has_no_denials() {
    let case = Case::new("default").args(&["--output-format", "text"]);
    let run = case.run();
    assert!(!run.stdout.contains("permission_denials"), "{}", run.stdout);
    assert!(!run.stdout.contains("permission_denied"), "{}", run.stdout);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
}
