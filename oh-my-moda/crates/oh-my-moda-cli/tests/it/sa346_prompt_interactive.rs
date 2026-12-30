//! SA-346 第 3 批（REQ-309 FR-309-17～21）：互動模式的 `UserPromptSubmit` hook。
//! 在 PTY 上執行真正的 ommd；以畫面與模型請求次數判定擋下與放行。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::{Sandbox, ESC};
use crate::d217_support::stub::{Reply, Stub, text};
use crate::sa346_prompt_support::{hook_on_marker, block, hook_texts, install, PROMPT};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

const WAIT: Duration = Duration::from_secs(30);
const SIZE: (u16, u16) = (120, 40);
const MARK: &str = "SA346-INTERACTIVE";

fn wait_for(screen: &crate::d214_support::screen::Screen, needle: &str) {
    // 由呼叫端透過 Term::wait 使用；此處僅供共用等待邏輯時參照。
    let _ = (screen, needle);
}

fn start_term(sb: &Sandbox, port: u16) -> Term {
    Term::start(sb, port, SIZE, &[])
}

/// 等待畫面（含捲動紀錄）出現 `needle`。
fn wait_screen(term: &Term, needle: &str) {
    term.wait(needle, |s| s.all().iter().any(|l| l.contains(needle)));
}

/// 等待第 `n` 個回合完成。
fn wait_done(term: &Term, n: usize) {
    term.wait_done(n);
}

#[test]
fn blocked_message_puts_text_back_and_no_request() {
    let sb = Sandbox::new();
    install(&sb, &[hook_on_marker(&sb, &block("WHY"))]);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("ok")])]);
    let mut term = start_term(&sb, port);
    term.send(format!("{MARK} BLOCK-ME world\r").as_str());
    wait_screen(&term, "UserPromptSubmit operation blocked by hook");
    // 輸入列保留原文。
    assert!(
        term.screen().lines().iter().any(|l| l.contains(&format!("{MARK} BLOCK-ME world"))),
        "輸入列應保留原文：{:?}",
        term.screen().lines()
    );
    assert_eq!(stub.received(), 0, "被擋下不得送給模型");
    // 清除輸入列後送一般訊息，請求恰好 1 個。
    term.send("\x15"); // Ctrl+U 清除目前輸入列
    term.send("normal message\r");
    wait_done(&term, 1);
    assert_eq!(stub.received(), 1, "清除後重新送出應產生 1 個請求");
}

#[test]
fn continued_false_does_not_put_text_back() {
    let sb = Sandbox::new();
    let stopped = json!({"continue": false, "stopReason": "WHY"}).to_string();
    install(&sb, &[hook_on_marker(&sb, &stopped)]);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("ok")])]);
    let mut term = start_term(&sb, port);
    term.send(format!("{MARK} BLOCK-ME world\r").as_str());
    wait_screen(&term, "Operation stopped by hook");
    // `continue: false` 不保留原文：輸入列不應出現原文。
    let input_rows: Vec<String> = term
        .screen()
        .lines()
        .iter()
        .filter(|l| l.starts_with("❯ "))
        .cloned()
        .collect();
    assert!(
        !input_rows.iter().any(|l| l.contains(&format!("{MARK} BLOCK-ME world"))),
        "輸入列不應保留原文：{input_rows:?}"
    );
    assert_eq!(stub.received(), 0, "被擋下不得送給模型");
}

#[test]
fn esc_interrupt_kills_hook_process() {
    let sb = Sandbox::new();
    let pid_file = sb.path("proj/hook-pid");
    let block_file = sb.path("proj/hook-block");
    fs::write(&block_file, block("WHY")).unwrap();
    let hook = json!({"type": "command", "command": format!(
        "echo $$ > '{}'; sleep 60; cat '{}'",
        pid_file.display(),
        block_file.display()
    )});
    install(&sb, &[hook]);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("ok")])]);
    let mut term = start_term(&sb, port);
    term.send("hello\r");
    // 等 hook 寫入自己的行程代號，不要用固定等待時間。
    let start = Instant::now();
    while !pid_file.exists() {
        assert!(start.elapsed() < WAIT, "hook 沒有寫入 pid");
        std::thread::sleep(Duration::from_millis(20));
    }
    let pid: u32 = fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    term.send(ESC);
    // 等 hook 行程結束（/proc/<pid> 消失）。
    let start = Instant::now();
    while Path::new(&format!("/proc/{pid}")).exists() {
        assert!(start.elapsed() < WAIT, "hook 行程 {pid} 未結束");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(stub.received(), 0, "中斷後不得送給模型");
}

#[test]
fn slash_commands_do_not_run_hook() {
    let sb = Sandbox::new();
    install(&sb, &[hook_on_marker(&sb, &block("WHY"))]);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("ok")])]);
    let mut term = start_term(&sb, port);
    for input in ["/help", "/clear"] {
        term.send(format!("{input}\r").as_str());
        wait_done(&term, 1);
    }
    assert_eq!(stub.received(), 0, "斜線指令不應觸發 hook");
    // 同一會話送一般訊息，hook 執行一次。
    term.send("normal message\r");
    wait_done(&term, 1);
    assert_eq!(stub.received(), 1, "一般訊息應產生 1 個請求");
}

#[test]
fn goal_blocked_shows_no_goal() {
    let sb = Sandbox::new();
    install(&sb, &[hook_on_marker(&sb, &block("WHY"))]);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("ok")])]);
    let mut term = start_term(&sb, port);
    term.send("/goal X\r");
    wait_screen(&term, "No goal set");
    assert_eq!(stub.received(), 0, "/goal 被擋下時目標不可設定，不得送給模型");
}

#[test]
fn additional_context_does_not_residual_after_long_goal() {
    let sb = Sandbox::new();
    let ctx = json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "additionalContext": "CTX"}});
    install(&sb, &[hook_on_marker(&sb, &ctx.to_string())]);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("ok")])]);
    let mut term = start_term(&sb, port);
    // 第一次送 /goal，條件加 4001 個字元，過長而不設定目標。
    let long = "A".repeat(4001);
    term.send(format!("/goal {long}\r").as_str());
    wait_screen(&term, "No goal set");
    // 再送一般訊息，請求中的 hook 內容應恰好一段（不會殘留第一次的內容）。
    term.send("normal message\r");
    wait_done(&term, 1);
    assert_eq!(stub.received(), 1);
    let req = stub.request(1);
    let hooks = hook_texts(&req);
    assert_eq!(hooks.len(), 1, "hook 內容應恰好一段，不得殘留：{hooks:?}");
    assert!(hooks[0].contains("CTX"), "hook 內容應帶 additionalContext：{hooks:?}");
}

#[test]
fn system_message_is_shown_to_user() {
    let sb = Sandbox::new();
    let sys = json!({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "systemMessage": "hi from hook"}});
    install(&sb, &[hook_on_marker(&sb, &sys.to_string())]);
    let (stub, port) = Stub::start(vec![Reply::Json(vec![text("ok")])]);
    let mut term = start_term(&sb, port);
    term.send("normal message\r");
    wait_screen(&term, "UserPromptSubmit says:");
    assert_eq!(stub.received(), 1, "systemMessage 不擋下訊息，應送給模型");
}
