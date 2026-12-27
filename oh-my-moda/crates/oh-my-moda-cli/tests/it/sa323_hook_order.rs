//! SA-323 × D-196：PreToolUse hook 的 `allow` 與 `updatedInput` 不能略過 Bash 的檔案規則（REQ-004 FR-004-07）。
#![cfg(unix)]

use crate::d196_support::{Case, decide, rewrite};
use serde_json::{Value, json};
use crate::d196_support;

const SECRET: &str = "TOPSECRET-VALUE";
const RULE: &str = "Edit(secret.txt)";

fn overwrite() -> Value {
    json!({"command": "echo x > secret.txt"})
}

/// 以 `permissions` 與回覆 `output` 的 hook 執行 `command`；回傳（tool_result, `secret.txt` 的內容）。
fn run(permissions: Value, output: &Value, command: Value) -> (String, String) {
    let case = Case::new("bypassPermissions").permissions(permissions).hook(output).call("bash", command);
    case.put("work/secret.txt", SECRET);
    let run = case.run();
    assert_eq!(case.runs(0), 1, "hook 應執行一次：{}", run.stderr);
    (run.result, std::fs::read_to_string(case.work("secret.txt")).unwrap())
}

fn assert_refused((result, content): (String, String)) {
    assert!(result.contains("\"is_error\":true") && result.contains(RULE), "{result}");
    assert_eq!(content, SECRET);
}

/// 沒有規則時 hook 的 `allow` 會放行，確認下面的拒絕來自規則。
#[test]
fn control_without_rules_the_file_is_overwritten() {
    let (result, content) = run(json!({}), &decide("allow"), overwrite());
    assert_eq!(content, "x\n", "{result}");
    let (result, content) = run(json!({}), &rewrite(decide("allow"), overwrite()), json!({"command": "true"}));
    assert_eq!(content, "x\n", "{result}");
}

#[test]
fn hook_allow_does_not_lift_a_file_deny() {
    assert_refused(run(json!({"deny": [RULE]}), &decide("allow"), overwrite()));
}

/// `ask` 規則也先於 hook 的 `allow`；`-p` 沒有人能回答，因此拒絕。
#[test]
fn hook_allow_does_not_lift_a_file_ask() {
    assert_refused(run(json!({"ask": [RULE]}), &decide("allow"), overwrite()));
}

/// 以改寫後的命令判定，與 hook 是否回 `allow` 無關。
#[test]
fn command_rewritten_by_the_hook_is_judged() {
    let harmless = json!({"command": "true"});
    for output in [decide("allow"), json!({"hookSpecificOutput": {}})] {
        assert_refused(run(json!({"deny": [RULE]}), &rewrite(output, overwrite()), harmless.clone()));
    }
}

/// 反過來：模型的命令會被擋，但 hook 已改成無害的命令時照常執行。
#[test]
fn harmless_rewrite_is_not_blocked_by_the_original_command() {
    let output = rewrite(decide("allow"), json!({"command": "echo REWRITTEN"}));
    let (result, content) = run(json!({"deny": [RULE]}), &output, overwrite());
    assert!(result.contains("REWRITTEN") && !result.contains("\"is_error\":true"), "{result}");
    assert_eq!(content, SECRET);
}

/// D-223：以改寫後的命令決定適用 `Read` 或 `Edit`。deny `Read` 時改寫成覆寫會執行，改寫成複製則拒絕。
#[test]
fn rule_mapping_follows_the_rewritten_command() {
    let deny = json!({"deny": ["Read(secret.txt)"]});
    let copy = json!({"command": "cp secret.txt new.txt"});
    let (result, content) = run(deny.clone(), &rewrite(decide("allow"), overwrite()), copy.clone());
    assert_eq!(content, "x\n", "{result}");
    let (result, content) = run(deny, &rewrite(decide("allow"), copy), overwrite());
    assert!(result.contains("\"is_error\":true") && result.contains("Read(secret.txt)"), "{result}");
    assert_eq!(content, SECRET);
}
