//! D-390：API 錯誤的 `result.subtype` 照 Claude Code 為 `success`＋`is_error: true`，結束碼不變。
//! 判斷只看錯誤型別：訊息文字相同但不是 API 錯誤的照舊。

use crate::d213_support::Sandbox;
use crate::d216_support::{Reply, Stub};
use serde_json::{json, Value};

/// 一次重試即放棄（預設 10 次約需 160 秒）。
const RETRY: (&str, &str) = ("CLAUDE_CODE_MAX_RETRIES", "1");
const SCHEMA: &str = r#"{"type":"object","properties":{"n":{"type":"integer"}},"required":["n"]}"#;

struct Run {
    code: Option<i32>,
    results: Vec<Value>,
    out: String,
}

fn run_with(replies: Vec<Reply>, format: &str, extra: &[&str], stdin: &str) -> Run {
    let stub = Stub::start(replies);
    let mut args = vec!["-p", "--permission-mode", "bypassPermissions", "--output-format", format];
    if format == "stream-json" {
        args.push("--verbose");
    }
    args.extend_from_slice(extra);
    let out = Sandbox::new().piped_with(stub.port, &[RETRY], &args, stdin);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let results = stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|v| v["type"] == "result")
        .collect();
    let out_text = format!("{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
    Run { code: out.status.code(), results, out: out_text }
}

/// 單一回合：(結束碼, subtype, is_error)。
fn check(name: &str, replies: Vec<Reply>, extra: &[&str], code: i32, subtype: &str, is_error: bool) -> Value {
    let run = run_with(replies, "json", &[extra, &["go"]].concat(), "");
    assert_eq!(run.results.len(), 1, "{name}: {}", run.out);
    let result = run.results[0].clone();
    assert_eq!(
        (run.code, &result["subtype"], &result["is_error"]),
        (Some(code), &json!(subtype), &json!(is_error)),
        "{name}: {}",
        run.out
    );
    result
}

fn api_error(name: &str, replies: Vec<Reply>, extra: &[&str]) -> Value {
    check(name, replies, extra, 1, "success", true)
}

fn ok(name: &str, replies: Vec<Reply>, extra: &[&str]) {
    check(name, replies, extra, 0, "success", false);
}

fn tool(command: &str) -> Reply {
    Reply::tool("bash", json!({"command": command}))
}

fn failed() -> Reply {
    Reply::error(500, "boom")
}

#[test]
fn http_errors_in_json_and_stream_json() {
    for format in ["json", "stream-json"] {
        for status in [500, 401] {
            let run = run_with(vec![Reply::error(status, "boom")], format, &["go"], "");
            let result = run.results.last().unwrap_or_else(|| panic!("{}", run.out));
            assert_eq!(
                (run.code, &result["subtype"], &result["is_error"]),
                (Some(1), &json!("success"), &json!(true)),
                "{format} {status}: {}",
                run.out
            );
        }
        let run = run_with(vec![Reply::text("done")], format, &["go"], "");
        let result = run.results.last().unwrap_or_else(|| panic!("{}", run.out));
        assert_eq!((run.code, &result["is_error"]), (Some(0), &json!(false)), "{format}: {}", run.out);
    }
}

#[test]
fn broken_responses_are_api_errors() {
    api_error("SSE error", vec![Reply::stream_error("overloaded")], &[]);
    api_error("partial output", vec![Reply::cut_stream("half")], &[]);
    api_error("empty response", vec![Reply::text("")], &[]);
    api_error("bad JSON", vec![Reply::raw(200, "{oops")], &[]);
    let fallback = ["--fallback-model", "other"];
    api_error("fallback exhausted", vec![Reply::error(529, "busy")], &fallback);
    ok("fallback succeeds", vec![Reply::error(529, "busy"), Reply::error(529, "busy"), Reply::text("done")], &fallback);
}

/// 收尾請求失敗仍是超限；上限未到時同一個 500 是 API 錯誤。
#[test]
fn turn_limit_stays_error_max_turns() {
    let replies = || vec![tool("true"), failed()];
    check("wrap-up 500", replies(), &["--max-turns", "2"], 1, "error_max_turns", true);
    api_error("within limit", replies(), &["--max-turns", "3"]);
    let replies = vec![tool("true"), Reply::text("wrapped up")];
    check("exceeded", replies, &["--max-turns", "2"], 1, "error_max_turns", true);
    api_error("message only", vec![Reply::error(400, "maximum iterations")], &[]);
}

#[test]
fn no_progress_is_not_an_api_error() {
    check("repeated call", vec![tool("true")], &[], 1, "error_during_execution", true);
    api_error("third request fails", vec![tool("true"), tool("true"), failed()], &[]);
}

#[test]
fn json_schema_runs() {
    let schema = ["--json-schema", SCHEMA];
    let result = api_error("schema with 500", vec![failed()], &schema);
    assert_eq!(result["structured_output"], Value::Null);
    let mismatch = Reply::tool("StructuredOutput", json!({"n": "x"}));
    check("mismatch", vec![mismatch], &schema, 1, "error_max_structured_output_retries", true);
}

/// 兩回合：各回合的 subtype 獨立，結束碼看最後一回合。
#[test]
fn stream_input_reports_each_turn() {
    let line = |text: &str| format!("{}\n", json!({"type": "user", "message": {"role": "user", "content": text}}));
    let stdin = line("a") + &line("b");
    let extra = ["--input-format", "stream-json"];
    let bad = || Reply::error(400, "boom");
    for (replies, code, errors) in [(vec![bad(), Reply::text("done")], 0, [true, false]), (vec![Reply::text("done"), bad()], 1, [false, true])] {
        let run = run_with(replies, "stream-json", &extra, &stdin);
        assert_eq!((run.code, run.results.len()), (Some(code), 2), "{}", run.out);
        for (result, is_error) in run.results.iter().zip(errors) {
            assert_eq!((&result["subtype"], &result["is_error"]), (&json!("success"), &json!(is_error)), "{}", run.out);
        }
    }
}

/// 互動模式的錯誤畫面不變：回應不可用的錯誤不是端點回錯，不套 `API Error:` 格式。
#[test]
fn interactive_screen_is_unchanged_for_empty_response() {
    let stub = Stub::start(vec![Reply::text("")]);
    let tui = Sandbox::new().ask(stub.port, 160, &[], "model returned an empty response");
    let screen = tui.screen().rows().join("\n");
    assert!(screen.contains("model returned an empty response (stop_reason="), "{screen}");
    assert!(!screen.contains("API Error"), "{screen}");
}
