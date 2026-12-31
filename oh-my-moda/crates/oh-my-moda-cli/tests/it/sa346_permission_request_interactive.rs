//! SA-346 第 2 個 commit：互動模式中 `PermissionRequest` hook 的決策（REQ-309，測試 16～19）。
//! 在 PTY 上執行真正的 ommd，參照 `d196_hook_ask_prompt.rs`。
#![cfg(target_os = "linux")]

use crate::d184_support::{Sandbox, Tui, tool, tool_result};
use serde_json::{Value, json};

const ALLOWED_BY: &str = "Allowed by PermissionRequest hook";
const DENIED_BY: &str = "Denied by PermissionRequest hook";
const ASK: &str = "Allow this action? [y/n]: ";

/// `touch <marker>` 呼叫 Bash。
fn touch(marker: &str) -> Value {
    json!({"command": format!("touch {marker}")})
}

/// PermissionRequest hook 輸出：`{"behavior": "allow"}`，寫入 `out.json`。
fn allow_handler(sb: &Sandbox) {
    let output = json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}}});
    std::fs::write(sb.path("out.json"), output.to_string()).unwrap();
    let command = format!("echo run >> '{}'; cat '{}'", sb.path("count").display(), sb.path("out.json").display());
    let hooks = json!({"PermissionRequest": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]});
    std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
    std::fs::write(sb.path("home/.claude/settings.json"), json!({"hooks": hooks, "permissions": json!({})}).to_string()).unwrap();
}

/// PermissionRequest hook 輸出：`{"behavior": "deny"}`，寫入 `out.json`。
fn deny_handler(sb: &Sandbox) {
    let output = json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "deny"}}});
    std::fs::write(sb.path("out.json"), output.to_string()).unwrap();
    let command = format!("echo run >> '{}'; cat '{}'", sb.path("count").display(), sb.path("out.json").display());
    let hooks = json!({"PermissionRequest": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]});
    std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
    std::fs::write(sb.path("home/.claude/settings.json"), json!({"hooks": hooks, "permissions": json!({})}).to_string()).unwrap();
}

/// PermissionRequest hook 輸出：延遲 3 秒後 `{"behavior": "allow"}`。
fn allow_delayed_handler(sb: &Sandbox, delay_secs: u64) {
    let output = json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "allow"}}});
    std::fs::write(sb.path("out.json"), output.to_string()).unwrap();
    let command = format!("sleep {delay_secs}; echo run >> '{}'; cat '{}'", sb.path("count").display(), sb.path("out.json").display());
    let hooks = json!({"PermissionRequest": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]});
    std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
    std::fs::write(sb.path("home/.claude/settings.json"), json!({"hooks": hooks, "permissions": json!({})}).to_string()).unwrap();
}

/// 等到詢問畫面，送出 `answer`，回傳詢問前的輸出。
fn answer(tui: &mut Tui, answer: &str) -> String {
    tui.wait_for(ASK);
    let raw = tui.raw();
    tui.send(answer);
    raw[..raw.find(ASK).unwrap()].to_string()
}

/// Test 16：hook 延遲 3 秒回 `allow` → 先出現詢問畫面，之後出現 `Allowed by PermissionRequest hook`，命令執行，接著還能輸入下一則訊息。
#[test]
fn sa346_permission_request_interactive_16_hook_delay_then_allow() {
    let sb = Sandbox::new();
    allow_delayed_handler(&sb, 3);
    let (mut tui, _stub) = sb.turn(&[], vec![tool("bash", touch("m1"))]);
    // 先出現詢問畫面
    let before = answer(&mut tui, "\x04"); // EOF 先拒絕這一次，為了測試畫面出現
    assert!(before.contains(ASK), "應先出現詢問畫面：{before:?}");

    // 重新啟動，這次等 hook 的 allow
    let sb = Sandbox::new();
    allow_delayed_handler(&sb, 3);
    let (mut tui, _stub) = sb.turn(&[], vec![tool("bash", touch("m1"))]);
    tui.wait_for(ASK);
    // hook 延遲 3 秒，此時應該還在詢問畫面
    let raw_before = tui.raw();
    assert!(raw_before.contains(ASK), "hook 尚未回應時應在詢問畫面：{raw_before:?}");
    // 等待 hook 完成
    std::thread::sleep(std::time::Duration::from_secs(4));
    let raw_after = tui.raw();
    assert!(raw_after.contains(ALLOWED_BY), "應出現 Allowed by PermissionRequest hook：{raw_after:?}");
    assert!(sb.path("proj/m1").exists(), "命令應執行：{}", raw_after);
    // 接著還能輸入下一則訊息
    tui.send("exit\r");
}

/// Test 17：hook 延遲 4 秒回 `deny`，使用者先答是 → 執行一次，沒有 `Denied by`。
#[test]
fn sa346_permission_request_interactive_17_user_answers_before_hook_deny() {
    let sb = Sandbox::new();
    allow_delayed_handler(&sb, 4); // 使用 deny handler 但延遲，讓使用者先回答
    // 實際上用 deny 內容，但延遲 4 秒
    let output = json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": {"behavior": "deny"}}});
    std::fs::write(sb.path("out.json"), output.to_string()).unwrap();
    let command = format!("sleep 4; echo run >> '{}'; cat '{}'", sb.path("count").display(), sb.path("out.json").display());
    let hooks = json!({"PermissionRequest": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]});
    std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
    std::fs::write(sb.path("home/.claude/settings.json"), json!({"hooks": hooks, "permissions": json!({})}).to_string()).unwrap();
    let (mut tui, _stub) = sb.turn(&[], vec![tool("bash", touch("m1"))]);
    tui.wait_for(ASK);
    // 使用者先答 y（在 hook 回應之前）
    tui.send("y\r");
    // hook 4 秒後回 deny，但使用者已先回答，應以使用者的決定為準
    std::thread::sleep(std::time::Duration::from_secs(5));
    let raw = tui.raw();
    assert!(sb.path("proj/m1").exists(), "使用者先答是，應執行：{raw:?}");
    assert!(!raw.contains(DENIED_BY), "使用者先回答時不應顯示 Denied by：{raw:?}");
}

/// Test 18：hook 立即回 `deny` → 沒執行，顯示 `Denied by PermissionRequest hook`，不會卡在詢問畫面。
#[test]
fn sa346_permission_request_interactive_18_hook_immediate_deny() {
    let sb = Sandbox::new();
    deny_handler(&sb);
    let (mut tui, _stub) = sb.turn(&[], vec![tool("bash", touch("m1"))]);
    // 應該直接顯示 Denied by，不會卡在詢問畫面
    tui.wait_for(DENIED_BY);
    let raw = tui.raw();
    assert!(!sb.path("proj/m1").exists(), "deny 時不得執行：{raw:?}");
    assert!(raw.contains(DENIED_BY), "應顯示 Denied by PermissionRequest hook：{raw:?}");
    // 不應卡在詢問畫面（不應再出現 ASK）
    assert!(!raw.contains(ASK), "不應再顯示詢問畫面：{raw:?}");
}

/// Test 19：hook 沒有決策 → 詢問畫面照常，答是後執行。
#[test]
fn sa346_permission_request_interactive_19_hook_no_decision() {
    let sb = Sandbox::new();
    // hook 輸出沒有有效決策（例如沒有 hookEventName）
    let output = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "decision": {"behavior": "allow"}}});
    std::fs::write(sb.path("out.json"), output.to_string()).unwrap();
    let command = format!("echo run >> '{}'; cat '{}'", sb.path("count").display(), sb.path("out.json").display());
    let hooks = json!({"PermissionRequest": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]});
    std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
    std::fs::write(sb.path("home/.claude/settings.json"), json!({"hooks": hooks, "permissions": json!({})}).to_string()).unwrap();
    let (mut tui, _stub) = sb.turn(&[], vec![tool("bash", touch("m1"))]);
    // 應該出現詢問畫面（hook 沒有決策）
    let before = answer(&mut tui, "y\r");
    assert!(before.contains(ASK), "hook 無決策時應出現詢問畫面：{before:?}");
    // 答是後應執行
    assert!(sb.path("proj/m1").exists(), "答是後應執行：{}", tui.raw());
}
