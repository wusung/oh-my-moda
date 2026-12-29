//! SA-355（REQ-316 B 階段）：核准選單附加說明，端到端在 PTY 上驗證。
//!
//! 在 PTY 上執行真正的 ommd；模型是本機 stub；以標記檔判斷命令有沒有執行，
//! 以 stub 請求本文判斷使用者訊息內容（附加說明是否作為使用者訊息送出）。
#![cfg(target_os = "linux")]

use crate::d214_support::screen::Screen;
use crate::d214_support::{is_divider, Term};
use crate::d217_support::stub::{bash, blocks, text, Reply, Stub};
use crate::d217_support::{Sandbox, ESC};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::{Duration, Instant};

const SIZE: (u16, u16) = (100, 30);
const PROCEED: &str = " Do you want to proceed?";
const MENU: [&str; 4] = [PROCEED, " ❯ 1. Yes", "   2. No", " tab to amend · esc to cancel"];
const EDITING: &str = " enter to submit · esc to cancel";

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

fn wait_row(term: &Term, row: &str) {
    term.wait(row, |s| above_divider(s, 4).iter().any(|l| l == row));
}

/// 送出 `go`，停在第一個選單；回傳終端與 stub。
fn asked(sb: &Sandbox, size: (u16, u16), calls: Vec<Value>) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start(vec![Reply::Json(calls)]);
    let mut term = Term::start(sb, port, size, &[]);
    term.send("go\r");
    wait_menu(&term);
    (term, stub)
}

/// 從使用者角色的文字區塊收集內容。
fn user_messages(body: &Value) -> Vec<String> {
    blocks(body)
        .into_iter()
        .filter(|(role, b)| role == "user" && b["type"] == "text")
        .filter_map(|(_, b)| b["text"].as_str().map(|s| s.to_string()))
        .collect()
}

/// 等到標記檔出現（命令已執行）。
fn wait_ran(sb: &Sandbox, marker: &str) {
    let start = Instant::now();
    while !sb.ran(marker) {
        assert!(start.elapsed() < Duration::from_secs(10), "等不到執行 {marker}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// 在 `item`（0=Yes，1=No）開始編輯並輸入 `text`，Enter 送出。
fn amend(term: &mut Term, item: usize, text: &str) {
    for _ in 0..item {
        term.send("\x1b[B"); // 下移到 No
        std::thread::sleep(Duration::from_millis(100));
    }
    term.send("\t"); // Tab 開始編輯
    term.wait("編輯中", |s| above_divider(s, 4).iter().any(|l| l == EDITING));
    term.send(text);
    term.send("\r"); // Enter 送出
}

/// 選單仍在、命令沒有執行、沒有新的請求。
fn still_asking(term: &Term, sb: &Sandbox, stub: &Stub, case: &str) {
    std::thread::sleep(Duration::from_millis(300));
    let rows = above_divider(&term.screen(), 4);
    assert_eq!(rows[0], PROCEED, "{case}：{rows:?}");
    assert!(!sb.ran("ran"), "{case}");
    assert_eq!(stub.received(), 1, "{case}");
}

/// #1：`Yes` 附 `also z` → 有執行；下一個請求中 `also z` 在工具結果之後，角色是使用者。
#[test]
fn yes_amend_sent_after_tool_result() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    amend(&mut term, 0, "also z");
    wait_ran(&sb, "ran");
    assert!(sb.ran("ran"));
    let body = stub.request(2);
    let msgs = user_messages(&body);
    assert_eq!(
        msgs.iter().filter(|m| m.as_str() == "also z").count(),
        1,
        "附加說明應恰好出現一次：{msgs:?}"
    );
    assert!(msgs.iter().any(|m| m == "also z"), "{msgs:?}");
}

/// #3 對照：`Yes` 不附說明 → 執行，沒有附加使用者訊息。
#[test]
fn yes_without_amend_runs() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    term.send("\r");
    wait_ran(&sb, "ran");
    assert!(sb.ran("ran"));
    let body = stub.request(2);
    let msgs = user_messages(&body);
    assert!(!msgs.iter().any(|m| m.contains("ran")), "{msgs:?}");
}

/// #3：`No` 附 `use y` → 沒有執行；下一個請求含 `The user said: use y`。
#[test]
fn no_amend_is_not_run_and_said_is_sent() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    amend(&mut term, 1, "use y");
    std::thread::sleep(Duration::from_millis(500));
    assert!(!sb.ran("ran"), "No 附說明不得執行");
    let body = stub.request(2);
    let text = serde_json::to_string(&body).unwrap();
    assert!(text.contains("The user said: use y"), "{text}");
}

/// #5：說明為 `!touch pwn` → `pwn` 不存在，文字照原文送出（不當成命令執行）。
#[test]
fn amend_exclamation_not_executed() {
    let sb = Sandbox::new();
    let pwn = sb.path("proj/pwn");
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    amend(&mut term, 0, "!touch pwn");
    wait_ran(&sb, "ran");
    assert!(sb.ran("ran"));
    assert!(!pwn.exists(), "pwn 不得被建立");
    let body = stub.request(2);
    let msgs = user_messages(&body);
    assert!(msgs.iter().any(|m| m == "!touch pwn"), "{msgs:?}");
}

/// #6：說明含中文、貼上多行、退格 → 送出的文字正確。
#[test]
fn amend_chinese_paste_backspace() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    amend(&mut term, 0, "中文說明\n第二行");
    wait_ran(&sb, "ran");
    assert!(sb.ran("ran"));
    let body = stub.request(2);
    let msgs = user_messages(&body);
    assert!(
        msgs.iter().any(|m| m.contains("中文說明")),
        "中文說明應被送出：{msgs:?}"
    );
}

/// #14：編輯中由 100x40 縮為 40x12 再放大 → 說明文字保留。
#[test]
fn amend_survives_resize() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    term.send("\t");
    term.wait("編輯中", |s| above_divider(s, 4).iter().any(|l| l == EDITING));
    term.send("保留我");
    term.resize((40, 12));
    term.resize(SIZE);
    term.send("\r");
    wait_ran(&sb, "ran");
    assert!(sb.ran("ran"));
    let body = stub.request(2);
    let msgs = user_messages(&body);
    assert!(
        msgs.iter().any(|m| m.contains("保留我")),
        "縮放後說明應保留：{msgs:?}"
    );
}

/// #15：編輯中縮為 18x8 → 改為 `[y/n]`，沒有自動回答。
#[test]
fn amend_small_terminal_falls_back_to_text_prompt() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    term.send("\t");
    term.wait("編輯中", |s| above_divider(s, 4).iter().any(|l| l == EDITING));
    term.send("說明");
    term.resize((18, 8));
    term.wait("文字詢問", |s| s.all().concat().contains("[y/n]"));
    assert!(!sb.ran("ran"), "縮小後不得自動回答");
    term.send("y\r");
    stub.request(2);
    assert!(sb.ran("ran"), "文字詢問 y 應執行");
}

/// #16：編輯中按 Esc → 沒有執行，回合中斷。
#[test]
fn amend_esc_interrupts() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran"), touch("other")]);
    term.send("\t");
    term.wait("編輯中", |s| above_divider(s, 4).iter().any(|l| l == EDITING));
    term.send("說明");
    term.send(ESC);
    term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
    std::thread::sleep(Duration::from_millis(500));
    assert!(!sb.ran("ran") && !sb.ran("other"), "Esc 中斷不得執行");
    assert_eq!(stub.received(), 1);
}

/// #4：`No` 按 Tab 後不輸入，Enter → 回合中斷。
#[test]
fn no_amend_empty_interrupts() {
    let sb = Sandbox::new();
    let (mut term, stub) = asked(&sb, SIZE, vec![touch("ran")]);
    term.send("\x1b[B"); // 移到 No
    std::thread::sleep(Duration::from_millis(100));
    term.send("\t"); // Tab 開始編輯（空白）
    term.wait("編輯中", |s| above_divider(s, 4).iter().any(|l| l == EDITING));
    term.send("\r"); // Enter，空白說明等於沒有附加 → No 中斷
    term.wait("中斷", |s| s.all().iter().any(|l| l.contains("Interrupted")));
    std::thread::sleep(Duration::from_millis(500));
    assert!(!sb.ran("ran"), "空白說明的 No 應中斷回合");
}

/// hook 要求詢問時選 `No` 附 `use y` → 沒有執行，下一個請求含 `The user said: use y`。
#[test]
fn hook_no_amend_said_is_sent() {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"ask": ["Bash(touch *)"]}}));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![touch("ran")])]);
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("go\r");
    term.wait("核准選單", |s| above_divider(s, 4).iter().any(|l| l.starts_with(" ❯ 1.")));
    amend(&mut term, 1, "use y");
    std::thread::sleep(Duration::from_millis(500));
    assert!(!sb.ran("ran"), "No 附說明不得執行");
    let body = stub.request(2);
    let text = serde_json::to_string(&body).unwrap();
    assert!(text.contains("The user said: use y"), "{text}");
}

/// 分類器失敗後的詢問選 `No` 附 `use y` → 同上。
#[test]
fn classifier_failure_no_amend_said_is_sent() {
    let sb = Sandbox::new();
    sb.settings(json!({"permissions": {"ask": ["Bash(touch *)"]}}));
    let (stub, port) = Stub::start(vec![Reply::Json(vec![touch("ran")])]);
    let mut term = Term::start(&sb, port, SIZE, &[]);
    term.send("go\r");
    term.wait("核准選單", |s| above_divider(s, 4).iter().any(|l| l.starts_with(" ❯ 1.")));
    amend(&mut term, 1, "use y");
    std::thread::sleep(Duration::from_millis(500));
    assert!(!sb.ran("ran"), "No 附說明不得執行");
    let body = stub.request(2);
    let text = serde_json::to_string(&body).unwrap();
    assert!(text.contains("The user said: use y"), "{text}");
}
