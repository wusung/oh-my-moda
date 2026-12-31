//! SA-346：互動模式中 `PermissionRequest` hook 與詢問同時進行，先決定者生效（REQ-309 FR-309-13）。
//! 在 PTY 上執行真正的 ommd：前半是逐行詢問（`TERM=dumb`），後半是固定底部區的選單。
#![cfg(target_os = "linux")]

use crate::d184_support::{self, tool, tool_result, Tui};
use crate::d214_support::Term;
use crate::d217_support::stub::{assert_complete, bash, result, Reply, Stub};
use crate::d217_support;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

const ALLOWED: &str = "Allowed by PermissionRequest hook";
const DENIED: &str = "Denied by PermissionRequest hook";
const ASK: &str = "Allow this action? [y/n]: ";
const PROCEED: &str = " Do you want to proceed?";
const LIMIT: Duration = Duration::from_secs(20);

/// 設定檔內容：hook 把行程編號寫到 `pid`，等 `delay` 秒後印出 `decision`（`null` 為沒有輸出）。
fn settings(pid: &Path, delay: u32, decision: Value) -> Value {
    let output = match decision {
        Value::Null => String::new(),
        decision => json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": decision}}).to_string(),
    };
    let command = format!("echo $$ > '{}'; sleep {delay}; printf '%s' '{output}'", pid.display());
    let handler = json!({"type": "command", "command": command, "timeout": 120});
    json!({"hooks": {"PermissionRequest": [{"matcher": "Bash", "hooks": [handler]}]}})
}

fn until(what: &str, ok: impl Fn() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < LIMIT, "等不到{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// hook 已開始執行；回傳它的行程編號。
fn started(pid: &Path) -> u32 {
    let read = || std::fs::read_to_string(pid).ok()?.trim().parse().ok();
    until("hook 開始", || read().is_some());
    read().unwrap()
}

/// 逐行詢問：送出 `go`，模型要執行 `touch m1`。
fn line_turn(delay: u32, decision: Value) -> (d184_support::Sandbox, Tui, Arc<d184_support::Stub>) {
    let sb = d184_support::Sandbox::new();
    std::fs::create_dir_all(sb.path("home/.claude")).unwrap();
    let config = settings(&sb.path("pid"), delay, decision);
    std::fs::write(sb.path("home/.claude/settings.json"), config.to_string()).unwrap();
    let (tui, stub) = sb.turn(&[], vec![tool("bash", json!({"command": "touch m1"}))]);
    (sb, tui, stub)
}

/// 詢問畫面關閉後鍵盤仍正常：下一則訊息送得到模型。
fn next_message_works(tui: &mut Tui, stub: &d184_support::Stub) {
    tui.wait_for("END");
    tui.send("next-message\r");
    assert!(stub.request(3).to_string().contains("next-message"));
}

#[test]
fn a_late_allow_closes_the_question() {
    let (sb, mut tui, stub) = line_turn(3, json!({"behavior": "allow"}));
    tui.wait_for(ASK);
    assert!(!sb.path("proj/m1").exists() && !tui.raw().contains(ALLOWED), "hook 還沒決定：{:?}", tui.raw());
    let answer = tool_result(&stub.request(2));
    assert!(!answer.contains("\"is_error\":true"), "{answer}");
    assert!(sb.path("proj/m1").exists());
    assert!(tui.raw().contains(ALLOWED), "{:?}", tui.raw());
    next_message_works(&mut tui, &stub);
}

/// 使用者先回答：以使用者為準，hook 被終止。
#[test]
fn the_user_can_answer_first() {
    let (sb, mut tui, stub) = line_turn(90, json!({"behavior": "deny"}));
    tui.wait_for(ASK);
    let pid = started(&sb.path("pid"));
    assert!(Path::new(&format!("/proc/{pid}")).exists(), "hook 還在執行");
    tui.send("y\r");
    let answer = tool_result(&stub.request(2));
    assert!(!answer.contains("\"is_error\":true"), "{answer}");
    assert!(sb.path("proj/m1").exists());
    until("hook 被終止", || !Path::new(&format!("/proc/{pid}")).exists());
    next_message_works(&mut tui, &stub);
    assert!(!tui.raw().contains(DENIED), "{:?}", tui.raw());
}

#[test]
fn a_deny_is_shown_and_sent_to_the_model() {
    let (sb, mut tui, stub) = line_turn(0, json!({"behavior": "deny", "message": "WHY-HOOK"}));
    let answer = tool_result(&stub.request(2));
    assert!(answer.contains("WHY-HOOK") && answer.contains("\"is_error\":true"), "{answer}");
    assert!(!sb.path("proj/m1").exists());
    assert!(tui.raw().contains(DENIED), "{:?}", tui.raw());
    next_message_works(&mut tui, &stub);
}

/// 沒有決策：照常等使用者回答。
#[test]
fn without_a_decision_the_user_answers() {
    let (sb, mut tui, stub) = line_turn(0, Value::Null);
    tui.wait_for(ASK);
    let pid = started(&sb.path("pid"));
    until("hook 結束", || !Path::new(&format!("/proc/{pid}")).exists());
    assert!(!sb.path("proj/m1").exists());
    tui.send("y\r");
    let answer = tool_result(&stub.request(2));
    assert!(!answer.contains("\"is_error\":true"), "{answer}");
    assert!(sb.path("proj/m1").exists());
    assert!(!tui.raw().contains(ALLOWED), "{:?}", tui.raw());
}

/// 固定底部區的選單：送出 `go`，等選單出現。
fn menu_turn(delay: u32, decision: Value) -> (d217_support::Sandbox, Term, Arc<Stub>) {
    let sb = d217_support::Sandbox::new();
    sb.settings(settings(&sb.path("pid"), delay, decision));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![bash("c1", "touch m1"), bash("c2", "touch m2")])]);
    let mut term = Term::start(&sb, port, (100, 30), &[]);
    term.send("go\r");
    term.wait("選單", |s| s.lines().iter().any(|l| l == PROCEED));
    (sb, term, stub)
}

#[test]
fn a_late_allow_closes_the_menu() {
    let (sb, mut term, stub) = menu_turn(2, json!({"behavior": "allow"}));
    let request = stub.request(2);
    assert_complete(&request);
    assert!(!result(&request, "c1").contains("denied") && sb.ran("m1") && sb.ran("m2"), "{request:#}");
    term.wait_done(1);
    let all = term.screen().all();
    assert!(!all.iter().any(|l| l == PROCEED), "選單已移除：{}", all.join("\n"));
    assert_eq!(all.iter().filter(|l| l.contains(ALLOWED)).count(), 2, "{}", all.join("\n"));
    term.send("next-message\r");
    assert!(stub.request(3).to_string().contains("next-message"));
}

/// `interrupt` 結束回合，會話仍可繼續，且每個工具呼叫都有結果。
#[test]
fn an_interrupt_ends_the_turn_and_the_session_continues() {
    let (sb, mut term, stub) = menu_turn(2, json!({"behavior": "deny", "message": "STOP-NOW", "interrupt": true}));
    term.wait("回合結束", |s| s.all().iter().any(|l| l.contains("STOP-NOW")) && crate::d214_support::idle(s));
    assert_eq!(stub.received(), 1);
    term.send("next-message\r");
    let request = stub.request(2);
    assert_complete(&request);
    assert!(result(&request, "c1").contains("STOP-NOW"), "{request:#}");
    assert!(result(&request, "c2").contains("not executed"), "{request:#}");
    assert!(!sb.ran("m1") && !sb.ran("m2"));
}
