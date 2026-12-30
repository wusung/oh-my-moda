//! SA-346 批次 1c：`PreToolUse` hook 的 `continue: false` 與 `stopReason`（REQ-309，B 表）。
//! 檢查送給模型的請求，不看模型的回答；每個「沒有出現」都有對照。
#![cfg(target_os = "linux")]

use crate::d196_support::{Case, run_marker, tool};
const APPROVER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/d183_approver.py");
use serde_json::{Value, json};

const BYPASS: &str = "bypassPermissions";

/// `{"continue": false, "stopReason": <reason>}`；hook 以 exit 0 結束。
fn cont(reason: &str) -> Value {
    json!({"continue": false, "stopReason": reason})
}

/// 給模型的一次回覆：以 `python3 s.py <marker>` 呼叫 Bash。
fn bash_call(id: &str, marker: &str) -> Value {
    json!({"type": "tool_use", "id": id, "name": "bash", "input": tool("bash", run_marker(marker))["input"]})
}

/// 結束回合的測試沒有下一次模型請求，因此加一個不做任何事的 PostToolUse hook，
/// 避免 `Case::run` 在沒有 tool_result 時斷言失敗；該 hook 不改變結果。
fn noop_post_tool(case: Case) -> Case {
    case.event("PostToolUse", "*").hook(&json!({}))
}

#[test]
fn sa346_continue_false_alone_ends_turn_after_the_tool() {
    // 單獨的 `continue: false`：工具照常執行，之後結束。
    let case = noop_post_tool(Case::new(BYPASS).event("PreToolUse", "*").hook_with(&json!({"continue": false}).to_string(), 0, json!({})));
    let run = case.run();
    assert!(case.exists("m1"), "工具應照常執行：{}", run.stderr);
    assert_eq!(run.requests.len(), 1, "結束回合後不得再請求模型：{:?}", run.requests);
    assert_eq!(run.code, Some(0));
    assert!(run.stdout.is_empty(), "[-p 無回答時不輸出：{:?}]", run.stdout);
    assert!(
        run.stderr.contains("PreToolUse:Bash hook ended the turn: Execution stopped by PreToolUse hook"),
        "{}",
        run.stderr
    );
}

#[test]
fn sa346_continue_false_with_allow_ends_turn() {
    // 加 `allow`：工具照常執行，之後結束；對照是單獨用法不給 stopReason。
    let mut output = cont("ALLOW-END");
    output["hookSpecificOutput"] = json!({"hookEventName": "PreToolUse", "permissionDecision": "allow", "permissionDecisionReason": "WHY-allow"});
    let case = noop_post_tool(Case::new(BYPASS).event("PreToolUse", "*").hook_with(&output.to_string(), 0, json!({})));
    let run = case.run();
    assert!(case.exists("m1"), "{}", run.stderr);
    assert_eq!(run.requests.len(), 1, "{}", run.stderr);
    assert_eq!(run.code, Some(0));
    assert!(run.stdout.is_empty(), "{:?}", run.stdout);
    assert!(run.stderr.contains("PreToolUse:Bash hook ended the turn: ALLOW-END"), "{}", run.stderr);
}

#[test]
fn sa346_continue_false_with_exit_1_ends_turn() {
    // 加 exit 1：工具照常執行，之後結束。
    let case = noop_post_tool(Case::new(BYPASS).event("PreToolUse", "*").hook_with(&cont("EXIT1").to_string(), 1, json!({})));
    let run = case.run();
    assert!(case.exists("m1"), "{}", run.stderr);
    assert_eq!(run.requests.len(), 1, "{}", run.stderr);
    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("PreToolUse:Bash hook ended the turn: EXIT1"), "{}", run.stderr);
}

#[test]
fn sa346_continue_false_with_deny_ends_turn_without_tool() {
    // 加 `deny`：工具不執行，之後結束。
    let mut output = cont("DENY-END");
    output["hookSpecificOutput"] = json!({"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "WHY-deny"});
    let case = noop_post_tool(Case::new(BYPASS).event("PreToolUse", "*").hook_with(&output.to_string(), 0, json!({})));
    let run = case.run();
    assert!(!case.exists("m1"), "被擋下時工具不得執行：{}", run.stderr);
    assert_eq!(run.requests.len(), 1, "{}", run.stderr);
    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("PreToolUse:Bash hook ended the turn: DENY-END"), "{}", run.stderr);
}

#[test]
fn sa346_continue_false_with_exit_2_ends_turn_without_tool() {
    // 加 exit 2：工具不執行，之後結束；理由來自 stderr，`stopReason` 仍套用。
    let case = noop_post_tool(Case::new(BYPASS).event("PreToolUse", "*").hook_with(&cont("EXIT2").to_string(), 2, json!({})));
    let run = case.run();
    assert!(!case.exists("m1"), "{}", run.stderr);
    assert_eq!(run.requests.len(), 1, "{}", run.stderr);
    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("PreToolUse:Bash hook ended the turn: EXIT2"), "{}", run.stderr);
}

#[test]
fn sa346_continue_false_with_ask_does_not_end_turn_in_print_mode() {
    // 加 `ask`，`-p` 沒有人能回答：拒絕，**不**結束，模型繼續。
    let mut output = cont("ASK-END");
    output["hookSpecificOutput"] = json!({"hookEventName": "PreToolUse", "permissionDecision": "ask", "permissionDecisionReason": "WHY-ask"});
    let case = Case::new(BYPASS).event("PreToolUse", "*").hook_with(&output.to_string(), 0, json!({}));
    let run = case.run();
    assert!(!case.exists("m1"), "{}", run.stderr);
    assert_eq!(run.requests.len(), 2, "拒絕時不結束，模型應繼續請求：{}", run.stderr);
    assert_eq!(run.code, Some(0));
    assert!(!run.stderr.contains("hook ended the turn"), "{}", run.stderr);
}

#[test]
fn sa346_continue_false_with_ask_allowed_ends_turn() {
    // 加 `ask` ＋ `continue: false`，permission prompt tool 回 allow：工具執行，之後結束（請求數 1）。
    let mut output = cont("ASK-END-ALLOW");
    output["hookSpecificOutput"] = json!({"hookEventName": "PreToolUse", "permissionDecision": "ask", "permissionDecisionReason": "WHY-ask"});
    let case = noop_post_tool(
        Case::new(BYPASS)
            .event("PreToolUse", "*")
            .hook_with(&output.to_string(), 0, json!({}))
            .approver_setting(json!({})),
    );
    let run = case.run();
    assert!(case.exists("m1"), "prompt tool 核准後工具應執行：{}", run.stderr);
    assert_eq!(run.requests.len(), 1, "核准後結束，不得再請求模型：{}", run.stderr);
    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("PreToolUse:Bash hook ended the turn: ASK-END-ALLOW"), "{}", run.stderr);
}

#[test]
fn sa346_two_tools_all_run_before_turn_ends() {
    // 同一批兩個工具：兩個都執行完才結束。
    let case = noop_post_tool(
        Case::new(BYPASS)
            .event("PreToolUse", "*")
            .hook_with(&cont("TWO").to_string(), 0, json!({}))
            .replies(vec![json!([bash_call("t1", "m1"), bash_call("t2", "m2")])]),
    );
    let run = case.run();
    assert!(case.exists("m1") && case.exists("m2"), "{}", run.stderr);
    assert_eq!(run.requests.len(), 1, "兩個工具執行完才結束：{}", run.stderr);
    assert_eq!(run.code, Some(0));
    assert!(run.stderr.contains("PreToolUse:Bash hook ended the turn: TWO"), "{}", run.stderr);
}

#[test]
fn sa346_continue_wrong_type_does_not_end_turn() {
    // `continue: "no"` 型別錯誤：工具執行，不結束；合法的 `false` 對照在第一項測試。
    let case = Case::new(BYPASS).event("PreToolUse", "*").hook_with(&json!({"continue": "no"}).to_string(), 0, json!({}));
    let run = case.run();
    assert!(case.exists("m1"), "{}", run.stderr);
    assert_eq!(run.requests.len(), 2, "型別錯誤不結束，模型應繼續請求：{}", run.stderr);
    assert_eq!(run.code, Some(0));
}
