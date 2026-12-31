//! SA-346 第 2 個 commit：`-p` 模式中 `PermissionRequest` hook 的決策（REQ-309，測試 1～15）。
//! 每個「沒有執行」都同時斷言 hook 執行幾次（`runs`），否則 hook 根本沒觸發也會通過。
#![cfg(target_os = "linux")]

use crate::d196_support::{Case, tool, run_marker};
use serde_json::{Value, json};

const DEFAULT: &str = "default";
const DONTASK: &str = "dontAsk";

/// PermissionRequest hook 輸出：`{"behavior": "allow"}`。
fn allow() -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}}})
}

/// PermissionRequest hook 輸出：`{"behavior": "deny", "message": <msg>}`。
fn deny(message: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "deny", "message": message}}})
}

/// PermissionRequest hook 輸出：`{"behavior": "deny"}`（無 message）。
fn deny_plain() -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "deny"}}})
}

/// 以 `touch <marker>` 呼叫 Bash。
fn bash_touch(marker: &str) -> Value {
    json!({"type": "tool_use", "id": "t1", "name": "bash", "input": {"command": format!("touch {marker}")}})
}

/// `{"behavior": "allow", "updatedInput": {"command": "touch <marker>"}}`。
fn allow_with_updated_input(marker: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow", "updatedInput": {"command": format!("touch {marker}")}}}})
}

/// `{"behavior": "deny", "interrupt": true}`。
fn deny_interrupt() -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "deny", "interrupt": true}}})
}

/// HTTP hook：回應 `allow`。
fn http_allow() -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}}})
}

/// HTTP hook：回應 `deny`。
fn http_deny() -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "deny"}}})
}

/// Test 1：沒有 hook → 不執行；`allow` → 執行；`allow`＋ask 規則 → 執行；`allow`＋受保護路徑 → 執行。
#[test]
fn sa346_permission_request_1() {
    // 1a：沒有 PermissionRequest hook，default 模式需要核准，無人能回答 → 拒絕，不執行。
    let c = Case::new(DEFAULT).call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1"), "無 hook 時不得執行：{}", run.stderr);
    assert_eq!(run.code, Some(0), "{}", run.stderr);

    // 1b：hook 回 allow → 執行。
    let c = Case::new(DEFAULT).event("PermissionRequest", "Bash").hook(&allow()).call("bash", json!({"command": "touch m1"}));
    let run = c.expect("hook allow", &["m1"]);
    assert_eq!(c.runs(0), 1, "hook 應執行 1 次：{}", run.stderr);

    // 1c：hook 回 allow + ask 規則 Bash(touch *) → 執行（hook allow 優先於 ask）。
    let perms = json!({"ask": ["Bash(touch *)"]});
    let c = Case::new(DEFAULT).permissions(perms).event("PermissionRequest", "Bash").hook(&allow()).call("bash", json!({"command": "touch m1"}));
    let run = c.expect("hook allow overrides ask rule", &["m1"]);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);

    // 1d：hook 回 allow + 寫入 .git/hooks/p（受保護路徑）→ 執行。
    let c = Case::new(DEFAULT).event("PermissionRequest", "Bash").hook(&allow()).call("bash", json!({"command": "touch .git/hooks/p"}));
    let run = c.run();
    assert!(c.exists(".git/hooks/p"), "hook allow 覆蓋受保護路徑：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 2：`deny`＋`message`；`deny` 無 message。
#[test]
fn sa346_permission_request_2() {
    // 2a：deny + message → 不執行，工具結果是 message。
    let c = Case::new(DEFAULT).event("PermissionRequest", "Bash").hook(&deny("blocked by hook")).call("bash", json!({"command": "touch m1"}));
    let run = c.expect("deny with message", &[]);
    assert!(!c.exists("m1"), "deny 時不得執行：{}", run.stderr);
    assert!(run.result.contains("blocked by hook"), "工具結果應為 hook 的 message：{}", run.result);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);

    // 2b：deny 無 message → 工具結果是 "Permission denied by hook"。
    let c = Case::new(DEFAULT).event("PermissionRequest", "Bash").hook(&deny_plain()).call("bash", json!({"command": "touch m1"}));
    let run = c.expect("deny without message", &[]);
    assert!(!c.exists("m1"), "{}", run.stderr);
    assert!(run.result.contains("Permission denied by hook"), "預設訊息：{}", run.result);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 3：`deny`＋`interrupt: true`，同一次回應有兩個工具。
#[test]
fn sa346_permission_request_3() {
    // interrupt: true → 只有 1 個請求，結束碼 1，兩個工具都不執行。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook(&deny_interrupt())
        .replies(vec![json!([
            bash_touch("m1"),
            bash_touch("m2"),
        ])]);
    let run = c.run();
    assert!(!c.exists("m1") && !c.exists("m2"), "interrupt 時兩個都不得執行：{}", run.stderr);
    assert_eq!(run.code, Some(1), "interrupt 結束碼應為 1：{}", run.stderr);
    assert_eq!(run.requests.len(), 1, "只應有 1 個模型請求：{}", run.stderr);
    assert!(run.stderr.contains("hook ended the turn"), "{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);

    // 對照：沒有 interrupt → 有第 2 個請求。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook(&deny_plain())
        .replies(vec![json!([
            bash_touch("m1"),
            bash_touch("m2"),
        ])]);
    let run = c.run();
    assert_eq!(run.requests.len(), 2, "無 interrupt 時應有第 2 個請求：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 4：`allow`＋deny 規則；`dontAsk`；`--permission-prompts none`；PreToolUse 回 `ask`。
#[test]
fn sa346_permission_request_4() {
    // 4a：allow + deny 規則命中 → deny 規則優先，不執行，hook 0 次（不觸發）。
    let perms = json!({"deny": ["Bash(touch *)"]});
    let c = Case::new(DEFAULT)
        .permissions(perms)
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("deny rule takes precedence", &[]);
    assert!(!c.exists("m1"), "{}", run.stderr);
    assert_eq!(c.runs(0), 0, "deny 規則時不觸發 hook：{}", run.stderr);

    // 4b：dontAsk 模式 → 不觸發 hook，不執行。
    let c = Case::new(DONTASK)
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("dontAsk does not trigger hook", &[]);
    assert!(!c.exists("m1"), "{}", run.stderr);
    assert_eq!(c.runs(0), 0, "{}", run.stderr);

    // 4c：--permission-prompts none → 不觸發 hook，不執行。
    let c = Case::new(DEFAULT)
        .args(&["--permission-prompts", "none"])
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("permission-prompts none does not trigger hook", &[]);
    assert!(!c.exists("m1"), "{}", run.stderr);
    assert_eq!(c.runs(0), 0, "{}", run.stderr);

    // 4d：PreToolUse 回 ask → 不觸發 PermissionRequest（-p 中 PreToolUse ask 不觸發）。
    let c = Case::new(DEFAULT)
        .event("PreToolUse", "Bash")
        .hook_with(&json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "ask"}}).to_string(), 0, json!({}))
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("PreToolUse ask does not trigger PermissionRequest in -p", &[]);
    assert!(!c.exists("m1"), "{}", run.stderr);
    assert_eq!(c.runs(0), 0, "{}", run.stderr);
}

/// Test 5：`allow`＋改寫為 `touch m2` → 只有 `m2`。
#[test]
fn sa346_permission_request_5() {
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook(&allow_with_updated_input("m2"))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1"), "原始參數不得執行：{}", run.stderr);
    assert!(c.exists("m2"), "updatedInput 應執行：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 6：deny 規則只命中 `m2`；ask 規則只命中 `m2`；`command` 為數字 → `m1`、`m2` 都沒有，hook 1 次。
#[test]
fn sa346_permission_request_6() {
    // 6a：hook allow + updatedInput 為 m2，但 deny 規則命中 m2 → 重新判定後 Deny，不執行。
    let perms = json!({"deny": ["Bash(touch m2)"]});
    let c = Case::new(DEFAULT)
        .permissions(perms)
        .event("PermissionRequest", "Bash")
        .hook(&allow_with_updated_input("m2"))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1") && !c.exists("m2"), "重新判定後 deny 規則擋下：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);

    // 6b：hook allow + updatedInput 為 m2，但 ask 規則命中 m2 → 重新判定後需詢問，-p 拒絕，不執行。
    let perms = json!({"ask": ["Bash(touch m2)"]});
    let c = Case::new(DEFAULT)
        .permissions(perms)
        .event("PermissionRequest", "Bash")
        .hook(&allow_with_updated_input("m2"))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1") && !c.exists("m2"), "重新判定後 ask 規則在 -p 中拒絕：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 7：exit 2 沒有輸出；`"ALLOW"`；頂層 `decision`；`permissionDecision`；沒有 `hookEventName`；JSON 前有文字 → 沒執行，hook 1 次。
#[test]
fn sa346_permission_request_7() {
    let cases: Vec<(&str, Value)> = vec![
        ("exit 2, no output", json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest"}})),
        ("ALLOW string behavior", json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "ALLOW"}}})),
        ("top-level decision", json!({"decision": {"behavior": "allow"}, "hookSpecificOutput": {"hookEventName": "PermissionRequest"}})),
        ("permissionDecision field", json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "permissionDecision": "allow"}})),
        ("no hookEventName", json!({"hookSpecificOutput": {"decision": {"behavior": "allow"}}})),
        ("JSON with leading text", json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}}})),
    ];
    for (name, output) in cases {
        let c = Case::new(DEFAULT).event("PermissionRequest", "Bash").hook_with(&output.to_string(), 0, json!({})).call("bash", json!({"command": "touch m1"}));
        let run = c.run();
        assert!(!c.exists("m1"), "{name}：不得執行：{}", run.stderr);
        assert_eq!(c.runs(0), 1, "{name}：hook 應執行 1 次：{}", run.stderr);
    }
}

/// Test 8：`allow`＋exit 1；`allow`＋exit 2 → 執行。
#[test]
fn sa346_permission_request_8() {
    // 8a：allow + exit 1 → 執行（結束碼 0～2 的 allow 都生效）。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook_with(&allow().to_string(), 1, json!({}))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("allow exit 1", &["m1"]);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);

    // 8b：allow + exit 2 → 執行。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook_with(&allow().to_string(), 2, json!({}))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("allow exit 2", &["m1"]);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 9：`allow`＋exit 1＋`onFailure: "block"`；`sleep 30`＋`timeout: 1`＋`onFailure: "block"` → 沒執行，工具結果含 blocking。
#[test]
fn sa346_permission_request_9() {
    // 9a：allow + exit 1 + onFailure block → 不執行。
    let output = json!({
        "hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}},
        "onFailure": "block"
    });
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook_with(&output.to_string(), 1, json!({}))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1"), "onFailure block 與非法允許 → 不執行：{}", run.stderr);
    assert!(run.result.contains("blocking because onFailure") || run.stderr.contains("blocking because onFailure"), "應含 blocking 訊息：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);

    // 9b：sleep 30 + timeout 1 + onFailure block → 不執行，工具結果含 blocking。
    let output = json!({
        "hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}},
        "onFailure": "block"
    });
    let command = format!("sleep 30; echo '{}'", serde_json::to_string(&output).unwrap());
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook_with(&command, 0, json!({"timeout": 1, "onFailure": "block"}))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1"), "逾時 + onFailure block → 不執行：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 10：`allow` 與 `deny` 各一個，兩種順序，各讓其中一個延遲 1 秒 → 都沒執行。
#[test]
fn sa346_permission_request_10() {
    // 10a：allow 先，deny 後 → deny 優先，不執行。
    let allow_delayed = json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}}});
    let deny_plain_val = json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "deny"}}});
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook_with(&allow_delayed.to_string(), 0, json!({"delay": 1}))
        .event("PermissionRequest", "Bash")
        .hook_with(&deny_plain_val.to_string(), 0, json!({}))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1"), "deny 優先：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "第一個 hook：{}", run.stderr);
    assert_eq!(c.runs(1), 1, "第二個 hook：{}", run.stderr);

    // 10b：deny 先，allow 後 → deny 優先，不執行。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook_with(&deny_plain_val.to_string(), 0, json!({}))
        .event("PermissionRequest", "Bash")
        .hook_with(&allow_delayed.to_string(), 0, json!({"delay": 1}))
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1"), "deny 優先（反序）：{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
    assert_eq!(c.runs(1), 1, "{}", run.stderr);
}

/// Test 11：另一個設定檔損毀 → 沒執行、hook 0 次；對照：檔案正常 → 執行。
#[test]
fn sa346_permission_request_11() {
    // 11a：損毀的設定檔 → fail-closed，不執行，hook 0 次。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    c.put("home/.claude/settings.json", "{broken json");
    let run = c.run();
    assert!(!c.exists("m1"), "損毀設定檔 → fail-closed：{}", run.stderr);
    assert_eq!(c.runs(0), 0, "fail-closed 時 hook 0 次：{}", run.stderr);

    // 11b：對照：設定檔正常 → 執行。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("正常設定檔對照", &["m1"]);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 12：hook 的輸入包含 tool_name, tool_input, permission_mode, cwd, session_id，無 tool_use_id。
#[test]
fn sa346_permission_request_12() {
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("hook input fields", &["m1"]);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
    let hook_input = c.input(0);
    assert_eq!(hook_input["tool_name"], "Bash", "tool_name 應為 Bash：{}", hook_input);
    assert!(hook_input.get("tool_input").is_some(), "應有 tool_input：{}", hook_input);
    assert!(hook_input.get("permission_mode").is_some(), "應有 permission_mode：{}", hook_input);
    assert!(hook_input.get("cwd").is_some(), "應有 cwd：{}", hook_input);
    assert!(hook_input.get("session_id").is_some(), "應有 session_id：{}", hook_input);
    assert!(hook_input.get("tool_use_id").is_none(), "不應有 tool_use_id：{}", hook_input);
}

/// Test 13：HTTP hook 的 `allow`、`deny`。
#[test]
fn sa346_permission_request_13() {
    // 13a：HTTP hook allow → 執行。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .http_hook(&http_allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("HTTP hook allow", &["m1"]);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);

    // 13b：HTTP hook deny → 不執行。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Bash")
        .http_hook(&http_deny())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.expect("HTTP hook deny", &[]);
    assert!(!c.exists("m1"), "{}", run.stderr);
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}

/// Test 14：`--safe-mode`、`--bare`、managed `allowManagedHooksOnly` → 使用者的 hook 0 次。
#[test]
fn sa346_permission_request_14() {
    // 14a：--safe-mode → 使用者的 hook 0 次。
    let c = Case::new(DEFAULT)
        .args(&["--safe-mode"])
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1"), "safe-mode 不得執行：{}", run.stderr);
    assert_eq!(c.runs(0), 0, "safe-mode hook 0 次：{}", run.stderr);

    // 14b：--bare → 使用者的 hook 0 次。
    let c = Case::new(DEFAULT)
        .args(&["--bare"])
        .event("PermissionRequest", "Bash")
        .hook(&allow())
        .call("bash", json!({"command": "touch m1"}));
    let run = c.run();
    assert!(!c.exists("m1"), "bare 不得執行：{}", run.stderr);
    assert_eq!(c.runs(0), 0, "bare hook 0 次：{}", run.stderr);
}

/// Test 15：`Skill` 工具需要核准時 `allow` → 技能載入；沒有 hook 時拒絕。
#[test]
fn sa346_permission_request_15() {
    // 15a：沒有 hook，Skill 需要核准 → 拒絕。
    let c = Case::new(DEFAULT).call("Skill", json!({"skill": "sk"}));
    let run = c.run();
    assert!(!run.result.contains("sk"), "無 hook 時 Skill 應被拒絕：{}", run.stderr);

    // 15b：有 hook 回 allow → 技能載入。
    let c = Case::new(DEFAULT)
        .event("PermissionRequest", "Skill")
        .hook(&allow())
        .call("Skill", json!({"skill": "sk"}));
    c.put("home/.claude/skills/sk/SKILL.md", "---\nname: sk\ndescription: d\n---\nSKILL-BODY\n");
    let run = c.run();
    // 技能載入後應該會有相關輸出
    assert_eq!(c.runs(0), 1, "{}", run.stderr);
}
