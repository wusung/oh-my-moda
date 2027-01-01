//! SA-427（REQ-403）端到端：子代理因 API 錯誤中止時，主代理收到的 `Agent` 工具結果。
#![cfg(unix)]

use crate::d217_support::stub::{blocks, text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::process::Stdio;
use std::sync::Arc;

const TERMINATED: &str = "Agent terminated early due to an API error: ";
const PARTIAL_NOTE: &str = "Everything below is PARTIAL output recovered from the agent before it was cut off.";

fn tool(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn agent_call() -> Reply {
    Reply::Json(vec![tool("agent", "Agent", json!({"description": "d", "prompt": "p", "subagent_type": "general-purpose"}))])
}

/// 子代理的第一個回應：文字與一個讀檔呼叫。
fn partial_turn() -> Reply {
    Reply::Json(vec![text("MARK-PARTIAL"), tool("r", "read", json!({"path": "note.txt"}))])
}

/// 端點的錯誤回應；`request_id` 用來確認原始本文沒有外流。
fn failed(status: u16, error_type: &str, message: &str) -> Reply {
    let body = json!({"type": "error", "error": {"type": error_type, "message": message}, "request_id": "MARK-RAWBODY"});
    Reply::Failed(status, body.to_string())
}

fn overloaded() -> Reply {
    failed(529, "overloaded_error", "MARK-APIERR")
}

/// `ommd -p go`，依序回覆 `replies`。
fn print(sb: &Sandbox, replies: Vec<Reply>) -> Arc<Stub> {
    std::fs::write(sb.path("proj/note.txt"), "note").unwrap();
    let (stub, port) = Stub::start(replies);
    let mut cmd = sb.command(port, &["-p", "go"]);
    cmd.env("CLAUDE_CODE_MAX_RETRIES", "1").stdin(Stdio::null());
    let out = cmd.output().unwrap();
    assert!(out.status.success() || stub.received() == 1, "{}", String::from_utf8_lossy(&out.stderr));
    stub
}

/// 子代理回覆 `sub` 時，主代理收到的 `Agent` 工具結果：（內容, is_error）。
fn agent_result(sub: Vec<Reply>) -> (String, bool) {
    let main_again = sub.len() + 2;
    let replies = std::iter::once(agent_call()).chain(sub).collect();
    let stub = print(&Sandbox::new(), replies);
    let found: Vec<Value> = blocks(&stub.request(main_again))
        .into_iter()
        .filter_map(|(_, b)| (b["tool_use_id"] == "agent").then_some(b))
        .collect();
    assert_eq!(found.len(), 1, "應恰好一個 Agent 結果：{found:?}");
    (found[0]["content"].to_string(), found[0]["is_error"] == true)
}

/// 中止且沒有部分輸出：回錯誤結果。
fn agent_error(sub: Vec<Reply>) -> String {
    let (out, is_error) = agent_result(sub);
    assert!(is_error, "應為錯誤結果：{out}");
    out
}

/// AC-403-01：已有文字時 429、529 回成功結果，附部分輸出。
#[test]
fn server_and_rate_limit_errors_return_partial_output() {
    for failure in [overloaded(), failed(429, "rate_limit_error", "MARK-APIERR")] {
        let (out, is_error) = agent_result(vec![partial_turn(), failure]);
        assert!(!is_error, "{out}");
        for part in [TERMINATED, PARTIAL_NOTE, "MARK-PARTIAL", "<tools-used-before-summary>Read<", "partial"] {
            assert!(out.contains(part), "{part}: {out}");
        }
    }
}

#[test]
fn tool_calls_without_text_return_no_partial_output() {
    let only_tool = Reply::Json(vec![tool("r", "read", json!({"path": "note.txt"}))]);
    let out = agent_error(vec![only_tool, overloaded()]);
    assert!(out.contains(TERMINATED) && !out.contains(PARTIAL_NOTE), "{out}");
}

#[test]
fn a_finished_agent_is_reported_as_completed() {
    let (out, is_error) = agent_result(vec![partial_turn(), Reply::Json(vec![text("sub done")])]);
    assert!(!is_error && out.contains("completed") && !out.contains("Agent terminated"), "{out}");
}

/// FR-403-05：超過上限的部分輸出存檔，只送預覽。
#[test]
fn oversized_partial_output_is_saved_instead_of_sent() {
    let long = format!("MARK-HEAD {} MARK-TAIL", "x".repeat(60_000));
    let turn = Reply::Json(vec![text(&long), tool("r", "read", json!({"path": "note.txt"}))]);
    let (out, is_error) = agent_result(vec![turn, overloaded()]);
    assert!(!is_error, "{out}");
    for part in [TERMINATED, "Output too large", "Full output saved to: ", "MARK-HEAD"] {
        assert!(out.contains(part), "{part}: {out}");
    }
    assert!(!out.contains("MARK-TAIL") && out.len() < 10_000, "{}", out.len());
}

/// AC-403-02、05：第一個請求就失敗 → 可讀的訊息，沒有原始 JSON，沒有部分輸出。
#[test]
fn failure_before_any_output_reports_type_status_and_model() {
    let out = agent_error(vec![overloaded()]);
    for part in [TERMINATED, "MARK-APIERR", "(error type server_error, HTTP 529, model sent to the API: stub)"] {
        assert!(out.contains(part), "{part}: {out}");
    }
    assert!(!out.contains("PARTIAL") && !out.contains("MARK-RAWBODY"), "{out}");
}

/// AC-403-03：部分輸出後回 400 → 不交回部分輸出。
#[test]
fn client_error_returns_no_partial_output() {
    let out = agent_error(vec![partial_turn(), failed(400, "invalid_request_error", "MARK-APIERR")]);
    assert!(out.contains(TERMINATED) && out.contains("(error type unknown, HTTP 400,"), "{out}");
    assert!(!out.contains("MARK-PARTIAL"), "{out}");
}

#[test]
fn body_without_message_is_not_pasted() {
    let out = agent_error(vec![Reply::Failed(529, json!({"request_id": "MARK-RAWBODY"}).to_string())]);
    assert!(out.contains("API Error: 529 status code") && !out.contains("MARK-RAWBODY"), "{out}");
    let plain = agent_error(vec![Reply::Failed(529, "MARK-RAW".to_string())]);
    assert!(plain.contains("MARK-RAW"), "對照：非 JSON 本文保留：{plain}");
}

/// NFR-403-01
#[test]
fn credentials_in_the_message_are_redacted() {
    let secret = "sk-ant-api03-FAKEFAKEFAKEFAKEFAKEFAKEFAKEFAKE";
    let out = agent_error(vec![failed(529, "overloaded_error", &format!("key Authorization: Bearer {secret} end"))]);
    assert!(out.contains(TERMINATED) && !out.contains(secret), "{out}");
}

#[test]
fn a_dropped_connection_is_not_reported_as_an_api_error() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/note.txt"), "note").unwrap();
    let (_stub, port) = Stub::start(vec![Reply::Drop]);
    let mut cmd = sb.command(port, &["-p", "go"]);
    cmd.env("CLAUDE_CODE_MAX_RETRIES", "1").stdin(Stdio::null());
    let out = cmd.output().unwrap();
    let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(all.contains("error") && !all.contains("Agent terminated"), "{all}");
}

#[test]
fn a_main_request_failure_is_not_reported_as_an_agent_failure() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/note.txt"), "note").unwrap();
    let (_stub, port) = Stub::start(vec![overloaded()]);
    let mut cmd = sb.command(port, &["-p", "go"]);
    cmd.env("CLAUDE_CODE_MAX_RETRIES", "1").stdin(Stdio::null());
    let out = cmd.output().unwrap();
    let all = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(all.contains("529") && !all.contains("Agent terminated"), "{all}");
}

/// PM 裁決 5：出錯時不觸發 `SubagentStop`。
#[test]
fn subagent_stop_runs_only_on_success() {
    for (second, runs) in [(overloaded(), false), (Reply::Json(vec![text("sub done")]), true)] {
        let sb = Sandbox::new();
        let hook = json!({"type": "command", "command": format!("cat >/dev/null; touch '{}'", sb.path("proj/stopped").display())});
        sb.settings(json!({"hooks": {"SubagentStop": [{"hooks": [hook]}]}}));
        print(&sb, vec![agent_call(), second]);
        assert_eq!(sb.ran("stopped"), runs);
    }
}
