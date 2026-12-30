//! SA-171（REQ-171）：`json`、`stream-json` 的 `permission_denials` 與 `permission_denied` 事件。
//! 模型預設呼叫一次 `python3 s.py m1`；標記檔 `m1` 存在表示命令執行了。
#![cfg(unix)]

use crate::d196_support::{decide, rewrite, run_marker, tool, Case, Run};
use crate::sa031_support::{user, Host, Reply};
use serde_json::{json, Value};

const JSON: &[&str] = &["--output-format", "json"];
const STREAM: &[&str] = &["--output-format", "stream-json"];

/// 拒絕一切的 `--permission-prompt-tool`。
const DENY_ALL: &str = r#"import json, sys
for line in sys.stdin:
    msg = json.loads(line) if line.strip() else {}
    if msg.get("id") is None:
        continue
    method, params = msg["method"], msg.get("params") or {}
    if method == "initialize":
        result = {"protocolVersion": params.get("protocolVersion"), "capabilities": {"tools": {}},
                  "serverInfo": {"name": "deny", "version": "0"}}
    elif method == "tools/list":
        result = {"tools": [{"name": "ask", "inputSchema": {"type": "object"}}]}
    elif method == "tools/call":
        text = json.dumps({"behavior": "deny", "message": "REJECTED-BY-TEST"})
        result = {"content": [{"type": "text", "text": text}]}
    else:
        result = {}
    print(json.dumps({"jsonrpc": "2.0", "id": msg["id"], "result": result}), flush=True)
"#;

fn call(id: &str, name: &str, input: Value) -> Value {
    let mut block = tool(name, input);
    block["id"] = json!(id);
    block
}

fn text(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

/// 每行一個 JSON；`json` 輸出只有一行 `result`。
fn events(run: &Run) -> Vec<Value> {
    run.stdout.lines().map(|l| serde_json::from_str(l).unwrap_or_else(|_| panic!("不是 JSON：{l}\n{}", run.stderr))).collect()
}

fn only(run: &Run, key: &str, value: &str) -> Value {
    let found: Vec<Value> = events(run).into_iter().filter(|e| e[key] == value).collect();
    assert_eq!(found.len(), 1, "{key}={value}\n{}\n{}", run.stdout, run.stderr);
    found[0].clone()
}

fn denials(run: &Run) -> Value {
    only(run, "type", "result")["permission_denials"].clone()
}

fn denied(id: &str, name: &str, input: Value, source: &str) -> Value {
    json!({"tool_name": name, "tool_use_id": id, "tool_input": input, "decision_reason_type": source})
}

/// 情境 1、8、9：沒有人能回答 → 一筆 `default_deny`。只加 allow 規則 → 空陣列，命令有執行。
/// 兩者的模型請求數相同；`text` 輸出不變，結束碼與 `json` 相同。
#[test]
fn a_denied_call_is_listed_in_the_result() {
    let case = Case::new("default").args(JSON);
    let refused = case.run();
    assert_eq!(denials(&refused), json!([denied("toolu_1", "bash", run_marker("m1"), "default_deny")]), "{}", refused.stderr);
    assert!(!case.exists("m1"));

    let case = Case::new("default").permissions(json!({"allow": ["Bash(python3 *)"]})).args(JSON);
    let allowed = case.run();
    assert_eq!(denials(&allowed), json!([]), "{}", allowed.stderr);
    assert!(case.exists("m1"), "{}", allowed.stderr);
    assert_eq!((refused.requests.len(), allowed.requests.len()), (2, 2));

    let plain = Case::new("default").args(&["--output-format", "text"]).run();
    assert!(plain.stdout.contains("END") && !plain.stdout.contains("permission_den"), "{}", plain.stdout);
    assert_eq!(plain.code, refused.code);
}

/// 情境 2：事件的欄位齊全，`tool_use_id` 就是 `assistant` 事件中那次呼叫的 `id`；`result` 與 `json` 輸出相同。
#[test]
fn stream_json_also_sends_an_event() {
    let run = Case::new("default").args(STREAM).run();
    let event = only(&run, "subtype", "permission_denied");
    let fields = (&event["type"], &event["tool_name"], &event["decision_reason_type"]);
    assert_eq!(fields, (&json!("system"), &json!("bash"), &json!("default_deny")), "{event}");
    let result = only(&run, "type", "result");
    assert_eq!(event["session_id"], result["session_id"]);
    for key in ["message", "uuid", "session_id"] {
        assert!(event[key].as_str().is_some_and(|s| !s.is_empty()), "{key}：{event}");
    }
    let all = events(&run);
    let blocks = all.iter().filter(|e| e["type"] == "assistant").filter_map(|e| e["message"]["content"].as_array()).flatten();
    let ids: Vec<&Value> = blocks.filter(|b| b["type"] == "tool_use").map(|b| &b["id"]).collect();
    assert_eq!(ids, [&event["tool_use_id"]]);
    assert_eq!(result["permission_denials"], json!([denied("toolu_1", "bash", run_marker("m1"), "default_deny")]));
}

/// 情境 3：deny 規則、hook、`--permission-prompt-tool` 各有自己的來源。
#[test]
fn each_source_has_its_own_type() {
    let run = Case::new("default").permissions(json!({"deny": ["Bash(python3 *)"]})).args(JSON).run();
    assert_eq!(denials(&run)[0]["decision_reason_type"], "permission_gate", "{}", run.stdout);

    let mut refuse = decide("deny");
    refuse["hookSpecificOutput"]["permissionDecisionReason"] = json!("已攔截：test-marker-123");
    let run = Case::new("default").hook(&refuse).args(STREAM).run();
    let event = only(&run, "subtype", "permission_denied");
    assert_eq!((&event["decision_reason_type"], &denials(&run)[0]["decision_reason_type"]), (&json!("hook"), &json!("hook")));
    assert!(event["message"].as_str().unwrap().contains("已攔截：test-marker-123"), "{event}");

    let case = Case::new("default").args(JSON);
    case.put("deny.py", DENY_ALL);
    let script = case.path("deny.py").to_str().unwrap().to_string();
    case.put("mcp.json", &json!({"mcpServers": {"no": {"command": "python3", "args": ["-I", script]}}}).to_string());
    let config = case.path("mcp.json").to_str().unwrap().to_string();
    let case = case.args(&["--mcp-config", &config, "--permission-prompt-tool", "mcp__no__ask"]);
    let run = case.run();
    assert!(run.result.contains("REJECTED-BY-TEST"), "{}\n{}", run.result, run.stderr);
    assert_eq!(denials(&run), json!([denied("toolu_1", "bash", run_marker("m1"), "user_prompt")]));
}

/// 情境 4：兩個工具依序被拒絕。
#[test]
fn denials_keep_their_order() {
    let write = json!({"path": "x.txt", "content": "hi"});
    let replies = vec![call("toolu_a", "bash", run_marker("m1")), call("toolu_b", "write", write.clone())];
    let run = Case::new("default").replies(replies).args(JSON).run();
    let expected = [denied("toolu_a", "bash", run_marker("m1"), "default_deny"), denied("toolu_b", "write", write, "default_deny")];
    assert_eq!(denials(&run), json!(expected), "{}", run.stderr);
}

/// 情境 5：deny 規則只符合 hook 改寫後的命令，`tool_input` 仍是模型原本的參數。
#[test]
fn a_rewritten_call_reports_the_original_input() {
    let case = Case::new("default")
        .hook(&rewrite(decide("allow"), run_marker("m2")))
        .permissions(json!({"deny": ["Bash(python3 s.py m2)"]}))
        .args(JSON);
    let run = case.run();
    assert_eq!(denials(&run), json!([denied("toolu_1", "bash", run_marker("m1"), "permission_gate")]), "{}", run.stderr);
    assert!(!case.exists("m1") && !case.exists("m2"));
}

/// 情境 6：子代理被拒絕的呼叫列在主會話的 `result`；轉送子代理訊息時也正常結束。
#[test]
fn a_subagent_denial_is_listed_in_the_main_result() {
    for forward in [&[][..], &["--forward-subagent-text"]] {
        let agent = json!({"description": "d", "prompt": "SUB-GO", "subagent_type": "general-purpose"});
        let replies = vec![call("toolu_main", "Agent", agent), call("toolu_sub", "bash", run_marker("m1")), text("SUB-END")];
        let case = Case::new("default").permissions(json!({"allow": ["Agent"]})).replies(replies).args(STREAM).args(forward);
        let run = case.run();
        assert_eq!(run.code, Some(0), "{}", run.stderr);
        assert_eq!(denials(&run), json!([denied("toolu_sub", "bash", run_marker("m1"), "default_deny")]), "{}\n{}", run.stdout, run.stderr);
        assert!(!case.exists("m1"));
        assert_eq!(run.stdout.contains("\"parent_tool_use_id\":\"toolu_main\""), !forward.is_empty(), "{}", run.stdout);
    }
}

/// 情境 7：stream-json 輸入的每個回合分開計。
#[test]
fn each_turn_lists_only_its_own_denials() {
    let host = Host::new(vec![Reply::Call("bash", json!({"command": "touch made"})), Reply::Say("R1"), Reply::Say("R2")]);
    let mut session = host.start(&[]);
    session.write(&user("M1"));
    session.wait_results(1); // 工具執行期間送達的訊息會併入同一回合
    session.write(&user("M2"));
    let done = session.finish();
    let listed: Vec<Value> = done.of("result").iter().map(|r| r["permission_denials"].clone()).collect();
    let first = denied("toolu_0", "bash", json!({"command": "touch made"}), "default_deny");
    assert_eq!((done.code, listed), (Some(0), vec![json!([first]), json!([])]), "{}", done.stderr);
}
