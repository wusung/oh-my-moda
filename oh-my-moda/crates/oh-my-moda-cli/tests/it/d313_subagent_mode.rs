//! D-313：會話中切換權限模式後，子代理要用父會話當下的模式（不是啟動時的模式）。
//!
//! 注意：ommd 不支援 Shift+Tab 切換模式（AC-203-07），會話中切換改用 `/permission-mode <mode>`，
//! 兩者都寫入父會話的 `PlanModeState`。模型以 stub 依序回覆；HOME 與 cwd 皆為 tempdir，只用假 token。
#![cfg(target_os = "linux")]

use crate::d184_support::*;
use serde_json::{json, Value};

const DONE: &str = "main-done";

fn agent_call() -> Value {
    tool("Agent", json!({"description": "d", "prompt": "write the file"}))
}

fn say(text: &str) -> Value {
    json!({"type": "text", "text": text})
}

/// 啟動 `--permission-mode bypassPermissions` 的互動 session；`switch` 非空時先送出該斜線命令。
/// 與 `Sandbox::turn` 不同：在送出 `go` 之前先切換模式。
fn session(sb: &Sandbox, switch: Option<&str>, replies: Vec<Value>) -> (Tui, std::sync::Arc<Stub>) {
    let stub = sb.serve(replies);
    let mut tui = Tui::spawn(sb.ommd(&["--interactive", "--permission-mode", "bypassPermissions"]));
    tui.wait_for("❯ ");
    if let Some(cmd) = switch {
        tui.send(&format!("{cmd}\r"));
        tui.wait_for("Permission mode set to");
    }
    (tui, stub)
}

/// (a) bypassPermissions 啟動，會話中切到 manual：子代理的 Write 必須詢問，回答前檔案不存在。
#[test]
fn d313_subagent_follows_mode_switched_mid_session() {
    let sb = Sandbox::new();
    let target = sb.path("proj/d313-a.txt");
    let (mut tui, stub) = session(
        &sb,
        Some("/permission-mode manual"),
        vec![agent_call(), tool("write", json!({"path": target.to_str().unwrap(), "content": "x"})), say("sub-done"), say(DONE)],
    );
    tui.send("go\r");
    let prompt = tui.prompt();
    // 詢問必須來自子代理的 Write（指向 d313-a.txt），且子代理已送出第 2 個請求。
    assert!(prompt.0.iter().any(|l| l.contains("d313-a.txt")), "詢問應指向子代理的 Write：{:?}", prompt.0);
    stub.request(2);
    assert!(!target.exists(), "回答前不應寫入");
    tui.send("\x04"); // 拒絕
    tui.wait_for(DONE);
    assert!(!target.exists(), "拒絕後不應寫入");
}

/// (b) 對照組：bypassPermissions 啟動且不切換：子代理的 Write 不詢問，直接寫入。
#[test]
fn d313_control_without_switch_writes_without_prompt() {
    let sb = Sandbox::new();
    let target = sb.path("proj/d313-b.txt");
    let (mut tui, _stub) = session(
        &sb,
        None,
        vec![agent_call(), tool("write", json!({"path": target.to_str().unwrap(), "content": "x"})), say("sub-done"), say(DONE)],
    );
    tui.send("go\r");
    tui.wait_for(DONE);
    assert!(!tui.raw().contains("Permission required for"), "對照組不應詢問");
    assert!(target.exists(), "對照組應寫入");
}

/// (c) bypassPermissions 啟動，會話中切到 plan：子代理的 Write 必須被拒絕，不寫入；
/// 送回子代理的 tool_result 為錯誤。
#[test]
fn d313_subagent_refused_in_plan_switched_mid_session() {
    let sb = Sandbox::new();
    let target = sb.path("proj/d313-c.txt");
    let (mut tui, stub) = session(
        &sb,
        Some("/permission-mode plan"),
        vec![agent_call(), tool("write", json!({"path": target.to_str().unwrap(), "content": "x"})), say("sub-done"), say(DONE)],
    );
    tui.send("go\r");
    // plan 模式下子代理的 Write 出現 Plan mode 詢問（子代理依父會話目前的模式判定）。
    let prompt = tui.prompt();
    assert!(prompt.0.iter().any(|l| l.contains("d313-c.txt")), "詢問應指向子代理的 Write：{:?}", prompt.0);
    assert!(prompt.unfolded().contains("Plan mode: write operations require approval"), "詢問應說明 plan 模式：{:?}", prompt.0);
    assert!(!target.exists(), "回答前不應寫入");
    tui.send("n\r"); // 拒絕
    std::thread::sleep(std::time::Duration::from_secs(20)); // 診斷用
    let raw = tui.raw();
    let tail: String = raw.chars().rev().take(1200).collect::<Vec<_>>().into_iter().rev().collect();
    assert_eq!(format!("{tail:?}"), "", "DIAG");
    tui.wait_for(DONE);
    assert!(!target.exists(), "拒絕後不應寫入");
    // 第 3 個請求＝子代理送回 Write 的結果（第 1 個主會話、第 2 個子代理）。
    let result = tool_result(&stub.request(3));
    assert!(result.contains("\"is_error\":true"), "子代理的工具結果應為拒絕：{result}");
}

fn tool_names(request: &Value) -> Vec<String> {
    request["tools"].as_array().expect("請求沒有 tools").iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
}

/// (g) 子代理的工具清單沒有 EnterPlanMode／ExitPlanMode；對照：主會話有。
#[test]
fn d313_subagent_has_no_plan_mode_tools_while_main_has_them() {
    let sb = Sandbox::new();
    let (mut tui, stub) = session(&sb, None, vec![agent_call(), say("sub-done"), say(DONE)]);
    tui.send("go\r");
    tui.wait_for(DONE);
    let main = tool_names(&stub.request(1));
    let sub = tool_names(&stub.request(2));
    assert!(main.iter().any(|n| n == "EnterPlanMode") && main.iter().any(|n| n == "ExitPlanMode"), "對照：主會話應有計畫模式工具：{main:?}");
    assert!(!sub.iter().any(|n| n == "EnterPlanMode" || n == "ExitPlanMode"), "子代理不應有計畫模式工具：{sub:?}");
}

/// (h) 子代理的提示是斜線命令 `/permission-mode manual`：父會話模式不變（對照：主會話的 Write 仍不詢問）。
#[test]
fn d313_subagent_slash_prompt_does_not_change_parent_mode() {
    let sb = Sandbox::new();
    let target = sb.path("proj/d313-h.txt");
    let (mut tui, stub) = session(
        &sb,
        None,
        vec![
            tool("Agent", json!({"description": "d", "prompt": "/permission-mode manual"})),
            say("sub-done"),
            tool("write", json!({"path": target.to_str().unwrap(), "content": "x"})),
            say(DONE),
        ],
    );
    tui.send("go\r");
    tui.wait_for(DONE);
    // 子代理確實收到該提示（第 2 個請求）。
    assert!(stub.request(2).to_string().contains("/permission-mode manual"), "子代理應收到斜線提示");
    assert!(!tui.raw().contains("Permission required for"), "父會話不應因子代理的提示改為 manual");
    assert!(target.exists(), "父會話的 Write 應照常寫入");
}

/// 與 `session` 相同，但以 `extra` 追加命令列參數（例：`--tools`）。
fn session_with(sb: &Sandbox, extra: &[&str], replies: Vec<Value>) -> (Tui, std::sync::Arc<Stub>) {
    let stub = sb.serve(replies);
    let mut args = vec!["--interactive", "--permission-mode", "bypassPermissions"];
    args.extend_from_slice(extra);
    let mut tui = Tui::spawn(sb.ommd(&args));
    tui.wait_for("❯ ");
    (tui, stub)
}

/// (f) 巢狀子代理（子代理再開子代理）沿用父會話當下的模式：會話以 bypass 啟動、切到 manual，第 2 層的 Write 必須詢問。
#[test]
fn d313_nested_subagent_follows_switched_mode() {
    let sb = Sandbox::new();
    let target = sb.path("proj/d313-f.txt");
    let (mut tui, stub) = session(
        &sb,
        Some("/permission-mode manual"),
        vec![
            agent_call(),
            agent_call(),
            tool("write", json!({"path": target.to_str().unwrap(), "content": "x"})),
            say("nested-done"),
            say("sub-done"),
            say(DONE),
        ],
    );
    tui.send("go\r");
    let prompt = tui.prompt();
    assert!(prompt.0.iter().any(|l| l.contains("d313-f.txt")), "詢問應指向第 2 層子代理的 Write：{:?}", prompt.0);
    stub.request(3);
    assert!(!target.exists(), "回答前不應寫入");
    tui.send("\x04"); // 拒絕
    tui.wait_for(DONE);
    assert!(!target.exists(), "拒絕後不應寫入");
}

/// (g) 類型 `tools` 明列 EnterPlanMode／ExitPlanMode（以 `--tools` 指定）：子代理仍不得持有；主會話仍持有。
#[test]
fn d313_subagent_drops_plan_mode_tools_even_when_listed() {
    let sb = Sandbox::new();
    let (mut tui, stub) = session_with(
        &sb,
        &["--tools", "Agent", "write", "EnterPlanMode", "ExitPlanMode"],
        vec![agent_call(), say("sub-done"), say(DONE)],
    );
    tui.send("go\r");
    tui.wait_for(DONE);
    let main = tool_names(&stub.request(1));
    let sub = tool_names(&stub.request(2));
    assert!(main.iter().any(|n| n == "EnterPlanMode") && main.iter().any(|n| n == "ExitPlanMode"), "對照：主會話應有計畫模式工具：{main:?}");
    assert!(!sub.iter().any(|n| n == "EnterPlanMode" || n == "ExitPlanMode"), "明列時子代理仍不應有計畫模式工具：{sub:?}");
}
