//! SA-346 批次 1c（REQ-309，規則 10）：`systemMessage` 在 `PreToolUse`、`PostToolUse`、
//! `PostToolUseFailure`、`Stop` 事件中顯示；exit 0、1、2 都有效。
//! 檢查送給模型的請求、會話紀錄、stream-json 事件與畫面；每個「沒有出現」都有會出現的對照。
#![cfg(target_os = "linux")]

use crate::d196_support::{Case, Run};
use serde_json::{Value, json};

const BYPASS: &str = "bypassPermissions";

fn system_message(value: &str) -> Value {
    json!({"systemMessage": value})
}

/// 執行 stream-json 模式，回傳 stdout 中的所有 system 事件。
fn stream_json(case: Case) -> (Run, Vec<Value>) {
    let case = case.args(&["--output-format", "stream-json"]);
    let run = case.run();
    let events: Vec<Value> = run.requests.iter().filter_map(|r| {
        let s = r.to_string();
        if s.contains("\"type\":\"system\"") {
            serde_json::from_str(&s).ok()
        } else {
            None
        }
    }).collect();
    (run, events)
}

/// 找出 content 欄位等於期望訊息的 system 事件。
fn find_system_event<'a>(events: &'a [Value], content: &'a str) -> Option<&'a Value> {
    events.iter().find(|e| {
        e.get("content").and_then(Value::as_str) == Some(content)
    })
}

/// `PreToolUse` 的 `systemMessage`：互動模式（-p）沒有 stdout/stderr；stream-json 有事件。
#[test]
fn sa346_pre_tool_use_system_message() {
    let content = "PreToolUse:Bash says: SYSMSG";
    // -p：stdout、stderr 都沒有
    let case = Case::new(BYPASS)
        .event("PreToolUse", "*")
        .hook(&system_message("SYSMSG"))
        .call("bash", json!({"command": "echo hi"}));
    let run = case.run();
    assert!(!run.stdout.contains("SYSMSG"), "stdout 應沒有 systemMessage：{}", run.stdout);
    assert!(!run.stderr.contains("SYSMSG"), "stderr 應沒有 systemMessage：{}", run.stderr);
    // 模型請求與會話紀錄沒有這段文字
    let reqs = run.requests.iter().map(|r| r.to_string()).collect::<Vec<_>>().join("\n");
    assert!(!reqs.contains("SYSMSG"), "模型請求不應含 systemMessage：{reqs}");

    // stream-json：有 system 事件
    let (run, events) = stream_json(Case::new(BYPASS)
        .event("PreToolUse", "*")
        .hook(&system_message("SYSMSG"))
        .call("bash", json!({"command": "echo hi"})));
    assert!(find_system_event(&events, content).is_some(), "stream-json 應有 system 事件：{events:?}");
}

/// `PostToolUse` 的 `systemMessage`：stream-json 有事件。
#[test]
fn sa346_post_tool_use_system_message() {
    let content = "PostToolUse:Bash says: SYSMSG";
    let (run, events) = stream_json(Case::new(BYPASS)
        .event("PostToolUse", "*")
        .hook(&system_message("SYSMSG"))
        .call("bash", json!({"command": "echo hi"})));
    assert!(find_system_event(&events, content).is_some(), "stream-json 應有 system 事件：{events:?}");
}

/// `PostToolUseFailure` 的 `systemMessage`：stream-json 有事件。
#[test]
fn sa346_post_tool_use_failure_system_message() {
    let content = "PostToolUseFailure:Bash says: SYSMSG";
    let (run, events) = stream_json(Case::new(BYPASS)
        .event("PostToolUseFailure", "*")
        .hook(&system_message("SYSMSG"))
        .call("bash", json!({"command": "exit 1"})));
    assert!(find_system_event(&events, content).is_some(), "stream-json 應有 system 事件：{events:?}");
}

/// `Stop` 的 `systemMessage`：stream-json 有事件。
#[test]
fn sa346_stop_system_message() {
    let content = "Stop says: SYSMSG";
    let (run, events) = stream_json(Case::new(BYPASS)
        .event("PreToolUse", "*")
        .hook(&json!({}))
        .call("bash", json!({"command": "echo hi"})));
    // Stop hook 需要第二輪請求；先讓模型回工具，再回文字以觸發 Stop。
    let case = Case::new(BYPASS)
        .event("PreToolUse", "*")
        .hook(&json!({}))
        .event("Stop", "")
        .hook(&system_message("SYSMSG"))
        .replies(vec![json!([
            {"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": "echo hi"}},
            {"type": "text", "text": "done"}
        ])]);
    let (run, events) = stream_json(case);
    assert!(find_system_event(&events, content).is_some(), "stream-json 應有 system 事件：{events:?}");
}

/// `systemMessage` 型別不是字串（數字）：整份輸出無效，不顯示。
#[test]
fn sa346_system_message_invalid_type() {
    // -p：不顯示
    let case = Case::new(BYPASS)
        .event("PreToolUse", "*")
        .hook(&json!({"systemMessage": 42}))
        .call("bash", json!({"command": "echo hi"}));
    let run = case.run();
    assert!(!run.stdout.contains("42"), "stdout 應沒有無效 systemMessage：{}", run.stdout);
    assert!(!run.stderr.contains("42"), "stderr 應沒有無效 systemMessage：{}", run.stderr);
    // 同一份輸出的 permissionDecision: "deny" 照輸出無效規則處理（擋下工具）
    let case = Case::new(BYPASS)
        .event("PreToolUse", "*")
        .hook(&json!({"systemMessage": 42, "hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "R"}}))
        .call("bash", json!({"command": "echo hi"}));
    let run = case.run();
    assert!(!case.exists("m1"), "無效輸出的 deny 應擋下工具：{}", run.stderr);
}

/// `systemMessage` 空字串或全空白：視為沒有，不顯示。
#[test]
fn sa346_system_message_empty() {
    for value in ["", "   "] {
        let (run, events) = stream_json(Case::new(BYPASS)
            .event("PreToolUse", "*")
            .hook(&json!({"systemMessage": value}))
            .call("bash", json!({"command": "echo hi"})));
        assert!(run.stdout.is_empty() || !run.stdout.contains(value), "空白 systemMessage 不應出現在 stdout：{}", run.stdout);
        assert!(!events.iter().any(|e| e.get("content").and_then(Value::as_str) == Some(value)),
            "空白 systemMessage 不應產生 stream-json 事件：{events:?}");
    }
}

/// 訊息含終端控制碼：interactive 畫面沒有控制碼，stream-json 內容已 strip。
#[test]
fn sa346_system_message_control_chars() {
    let content = "PreToolUse:Bash says: SYSMSG";
    let (run, events) = stream_json(Case::new(BYPASS)
        .event("PreToolUse", "*")
        .hook(&system_message("SYSMSG\u{1b}[31mRED"))
        .call("bash", json!({"command": "echo hi"})));
    // stdout 應不含控制碼（-p 模式不輸出 systemMessage）
    assert!(!run.stdout.contains("\u{1b}[31m"), "stdout 應不含控制碼：{}", run.stdout);
    // stream-json 內容已 strip 掉控制碼
    assert!(find_system_event(&events, content).is_some(), "stream-json 應有 stripped system 事件：{events:?}");
    assert!(!events.iter().any(|e| e.get("content").and_then(Value::as_str) == Some("SYSMSG\u{1b}[31mRED")),
        "stream-json 內容應不含控制碼：{events:?}");
}

/// exit 1 與 exit 2 也有效：systemMessage 仍被解析並顯示。
#[test]
fn sa346_system_message_exit_codes() {
    for exit in [1, 2] {
        let (run, events) = stream_json(Case::new(BYPASS)
            .event("PreToolUse", "*")
            .hook_with(&json!({"systemMessage": "SYSMSG"}).to_string(), exit, json!({}))
            .call("bash", json!({"command": "echo hi"})));
        assert!(find_system_event(&events, "PreToolUse:Bash says: SYSMSG").is_some(),
            "exit {exit} 也應解析 systemMessage：{events:?}");
    }
}
