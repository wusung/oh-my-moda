//! SA-355（REQ-316 B 階段）：核准選單的附加說明。在 PTY 上執行真正的 ommd，模型是本機 stub。
//!
//! 以標記檔判斷命令有沒有執行，以 stub 收到的請求判斷說明送到哪裡，以畫面判斷說明顯示幾次。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::{flat, is_divider, Term};
use crate::d217_support::stub::{assert_complete, bash, blocks, count_text, result, text, Reply, Stub};
use crate::d217_support::{Sandbox, ESC, STEP};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SIZE: (u16, u16) = (100, 40);
const DOWN: &str = "\x1b[B";
const MENU: [&str; 4] = [" Do you want to proceed?", " ❯ 1. Yes", "   2. No", " tab to amend · esc to cancel"];
const EDITING: &str = " enter to submit · esc to cancel";
const YES: usize = 0;
const NO: usize = 1;

fn touch(marker: &str) -> Value {
    bash(marker, &format!("touch {marker}"))
}

fn above_divider(screen: &Screen, n: usize) -> Vec<String> {
    let lines = screen.lines();
    let end = lines.iter().position(|l| is_divider(l)).unwrap_or(0);
    lines[end.saturating_sub(n)..end].to_vec()
}

fn wait_menu(term: &Term) {
    term.wait("核准選單", |s| above_divider(s, 4) == MENU);
}

fn is_editing(screen: &Screen) -> bool {
    above_divider(screen, 1) == [EDITING]
}

/// 送出 `go`，停在第一個選單。
fn asked(sb: &Sandbox, calls: Vec<Value>) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start(vec![Reply::Json(calls)]);
    (open(sb, port, &[]), stub)
}

fn open(sb: &Sandbox, port: u16, args: &[&str]) -> Term {
    let mut term = Term::start(sb, port, SIZE, args);
    term.send("go\r");
    wait_menu(&term);
    term
}

/// 在 `item` 按 Tab 開始編輯。
fn edit(term: &mut Term, item: usize) {
    if item == NO {
        term.send(DOWN);
        term.wait("移到 No", |s| above_divider(s, 2)[0] == " ❯ 2. No");
    }
    term.send("\t");
    term.wait("編輯中", is_editing);
}

/// 輸入 `keys`，等到畫面出現 `shown`（忽略空白）。
fn type_text(term: &mut Term, keys: &str, shown: &str) {
    term.send(keys);
    let want: String = shown.split_whitespace().collect();
    term.wait(shown, |s| is_editing(s) && flat(&above_divider(s, 6)).contains(&want));
}

fn amend(term: &mut Term, item: usize, said: &str) {
    edit(term, item);
    type_text(term, said, said);
    term.send("\r");
}

fn wait_ran(sb: &Sandbox, marker: &str) {
    let start = Instant::now();
    while !sb.ran(marker) {
        assert!(start.elapsed() < STEP, "等不到執行 {marker}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// `said` 以使用者訊息的樣式恰好顯示一次。
fn assert_echoed_once(term: &Term, said: &str) {
    let row = format!("❯ {said}");
    let count = |s: &Screen| s.all().iter().filter(|l| l.trim_end() == row).count();
    term.wait(&row, |s| count(s) >= 1);
    assert_eq!(count(&term.screen()), 1, "{}", term.screen().all().join("\n"));
}

/// 最後一則 user 訊息的區塊：工具結果寫成 `result:<id>`，文字照原文。
fn last_user_blocks(body: &Value) -> Vec<String> {
    let messages = body["messages"].as_array().unwrap();
    let last = messages.last().unwrap();
    assert_eq!(last["role"], "user", "{body:#}");
    let content = last["content"].as_array().unwrap();
    let shown = content.iter().map(|b| match b["type"].as_str() {
        Some("tool_result") => format!("result:{}", b["tool_use_id"].as_str().unwrap()),
        _ => b["text"].as_str().unwrap_or_default().to_string(),
    });
    shown.collect()
}

fn assert_said(body: &Value, id: &str, said: &str) {
    let result = result(body, id);
    assert!(result.contains(&format!("The user said: {said}")), "{result}");
    assert_complete(body);
}

/// #1：`Yes` 的說明在工具結果之後以使用者訊息送出，畫面顯示一次。
#[test]
fn yes_text_follows_the_tool_result() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran")]);
    amend(&mut term, YES, "also z");
    let body = stub.request(2);
    assert!(sb.ran("ran"));
    assert_eq!(last_user_blocks(&body), ["result:ran", "also z"], "{body:#}");
    assert_complete(&body);
    assert_echoed_once(&term, "also z");
}

/// #1 的對照：沒有附說明時只有工具結果。
#[test]
fn yes_without_text_sends_only_the_result() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran")]);
    edit(&mut term, YES);
    term.send("\r");
    let body = stub.request(2);
    assert!(sb.ran("ran"));
    assert_eq!(last_user_blocks(&body), ["result:ran"], "{body:#}");
}

/// #2：同一批兩個呼叫，結果相連，說明在兩者之後。
#[test]
fn yes_text_waits_for_the_whole_batch() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("first"), touch("second")]);
    amend(&mut term, YES, "also z");
    wait_ran(&sb, "first");
    wait_menu(&term);
    assert_eq!(stub.received(), 1);
    term.send("\r");
    let body = stub.request(2);
    assert!(sb.ran("second"));
    assert_eq!(last_user_blocks(&body), ["result:first", "result:second", "also z"], "{body:#}");
    assert_complete(&body);
}

/// #3：`No` 附說明不中斷回合；同一批的下一個呼叫照常詢問。
#[test]
fn no_text_goes_into_the_refusal_and_the_turn_continues() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran"), touch("other")]);
    amend(&mut term, NO, "use y");
    wait_menu(&term);
    term.send("\r");
    let body = stub.request(2);
    assert!(!sb.ran("ran") && sb.ran("other"));
    assert_said(&body, "ran", "use y");
    assert!(!result(&body, "other").contains("The user said"), "{body:#}");
    assert_eq!(count_text(&body, "use y"), 0, "拒絕的說明只在工具結果內");
    assert_echoed_once(&term, "use y");
}

/// #4：`No` 沒有輸入文字時中斷回合。
#[test]
fn no_without_text_interrupts() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran"), touch("other")]);
    edit(&mut term, NO);
    term.send("\r");
    term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
    std::thread::sleep(Duration::from_secs(3));
    assert!(!sb.ran("ran") && !sb.ran("other"));
    assert_eq!(stub.received(), 1);
}

/// #5：`!` 開頭的說明是文字，不執行。
#[test]
fn text_is_never_run_as_a_command() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran")]);
    amend(&mut term, YES, "!touch pwn");
    let body = stub.request(2);
    assert_eq!(count_text(&body, "!touch pwn"), 1, "{body:#}");
    term.wait_done(1);
    assert!(sb.ran("ran") && !sb.ran("pwn"));
}

/// #6：貼上的換行保留、退格一次刪一個中文字。
#[test]
fn pasted_lines_and_backspace() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran")]);
    edit(&mut term, YES);
    type_text(&mut term, "\x1b[200~中文說明\n第二行錯\x1b[201~", "中文說明 第二行錯");
    term.send("\x7f");
    term.wait("刪除一個字", |s| is_editing(s) && !flat(&above_divider(s, 6)).contains('錯'));
    assert_eq!(stub.received(), 1, "貼上的換行不送出");
    term.send("\r");
    let body = stub.request(2);
    assert_eq!(count_text(&body, "中文說明\n第二行"), 1, "{body:#}");
}

/// #7：說明寫入會話，恢復後仍在原位置。
#[test]
fn text_survives_a_restart() {
    let sb = Sandbox::new();
    let (stub, port) = Stub::start(vec![Reply::Json(vec![touch("ran")])]);
    let mut term = open(&sb, port, &[]);
    amend(&mut term, YES, "also z");
    stub.request(2);
    term.wait_done(1);
    drop(term);
    assert!(sb.print(port, &["--continue", "-p", "again"], &[]));
    let body = stub.request(3);
    assert_eq!((count_text(&body, "also z"), count_text(&body, "again")), (1, 1), "{body:#}");
    assert_complete(&body);
    let all = blocks(&body);
    let at = |ok: &dyn Fn(&Value) -> bool| all.iter().position(|(_, b)| ok(b)).unwrap();
    assert!(at(&|b| b["tool_use_id"] == "ran") < at(&|b| b["text"] == "also z"), "{body:#}");
}

/// #14：編輯中縮放，文字保留。
#[test]
fn text_survives_resizing() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran")]);
    edit(&mut term, YES);
    type_text(&mut term, "保留我", "保留我");
    for size in [(40, 12), SIZE] {
        term.resize(size);
        let width = usize::from(size.0);
        term.wait("重畫", |s| {
            let divider = s.lines().iter().find(|l| is_divider(l)).map(|l| l.chars().count());
            divider == Some(width) && is_editing(s) && flat(&above_divider(s, 6)).contains("保留我")
        });
    }
    assert_eq!(stub.received(), 1);
    term.send("\r");
    let body = stub.request(2);
    assert_eq!(count_text(&body, "保留我"), 1, "{body:#}");
}

/// #15：編輯中縮到放不下選單時改為文字詢問，不自動回答。
#[test]
fn a_tiny_terminal_falls_back_to_the_text_prompt() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran")]);
    edit(&mut term, YES);
    type_text(&mut term, "draft", "draft");
    term.resize((18, 8));
    term.wait("文字詢問", |s| flat(&s.all()).contains("[y/n]"));
    std::thread::sleep(Duration::from_millis(500));
    assert!(!sb.ran("ran"));
    assert_eq!(stub.received(), 1);
    term.send("y\r");
    stub.request(2);
    assert!(sb.ran("ran"));
}

/// #16：編輯中按 Esc 中斷回合。
#[test]
fn escape_while_editing_interrupts() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, vec![touch("ran"), touch("other")]);
    edit(&mut term, YES);
    type_text(&mut term, "draft", "draft");
    term.send(ESC);
    term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
    std::thread::sleep(Duration::from_millis(500));
    assert!(!sb.ran("ran") && !sb.ran("other"));
    assert_eq!(stub.received(), 1);
}

/// hook 要求詢問時，`No` 的說明也送給模型。
#[test]
fn hook_prompt_sends_the_refusal_text() {
    let sb = Sandbox::new();
    let output = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "ask",
        "permissionDecisionReason": "WHY-hook"}});
    std::fs::write(sb.path("out.json"), output.to_string()).unwrap();
    let command = format!("cat '{}'", sb.path("out.json").display());
    sb.settings(json!({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": command}]}]}}));
    let (mut term, stub) = asked(&sb, vec![touch("ran")]);
    assert!(flat(&term.screen().all()).contains("WHY-hook"), "應為 hook 的詢問：\n{}", term.screen().all().join("\n"));
    amend(&mut term, NO, "use y");
    let body = stub.request(2);
    assert!(!sb.ran("ran"));
    assert_said(&body, "ran", "use y");
}

/// auto 模式，分類器的回覆無法解析：停在詢問。第 2 個請求必須是分類器的。
fn classifier_failed(sb: &Sandbox) -> (Term, Arc<Stub>) {
    let call = bash("t1", "sh -c 'touch ran'");
    let (stub, port) = Stub::start(vec![Reply::Json(vec![call]), Reply::Json(vec![text("unsure")])]);
    let term = open(sb, port, &["--permission-mode", "auto"]);
    let second = stub.request(2).to_string();
    assert!(second.contains("You are a permission classifier"), "{second}");
    assert_eq!(stub.received(), 2);
    assert!(!sb.ran("ran"));
    (term, stub)
}

/// #17：分類器失敗後的詢問選 `Yes` 附說明。
#[test]
fn classifier_failure_yes_text() {
    let sb = Sandbox::new();
    let (mut term, stub) = classifier_failed(&sb);
    amend(&mut term, YES, "also z");
    let body = stub.request(3);
    assert!(sb.ran("ran"));
    assert_eq!(last_user_blocks(&body), ["result:t1", "also z"], "{body:#}");
}

/// 分類器失敗後的詢問選 `No` 附說明。
#[test]
fn classifier_failure_no_text() {
    let sb = Sandbox::new();
    let (mut term, stub) = classifier_failed(&sb);
    amend(&mut term, NO, "use y");
    let body = stub.request(3);
    assert!(!sb.ran("ran"));
    assert_said(&body, "t1", "use y");
}
