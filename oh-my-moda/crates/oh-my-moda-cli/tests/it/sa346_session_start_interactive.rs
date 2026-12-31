//! SA-346 批次 4 第 1 段（REQ-309 FR-309-17）：互動模式的 `SessionStart` hook，在 PTY 上執行真正的 ommd。
#![cfg(target_os = "linux")]

use crate::d187_support::d114_support::{alive, wait_for};
use crate::d214_support::Term;
use crate::d217_support::stub::Stub;
use crate::d217_support::{Sandbox, ESC, STEP};
use crate::sa346_prompt_interactive::{input_row, start, wait_input, wait_text};
use crate::sa346_prompt_support::{endless, hook, inputs, on_start, start_texts, user_texts};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const CTRL_U: &str = "\x15";

/// 等到送出的訊息離開輸入列、顯示在對話中。
fn wait_submitted(term: &Term, text: &str) {
    term.wait("訊息已送出", |s| !input_row(s).contains(text) && s.all().iter().any(|l| l.contains(text)));
}

/// 等到含有 `text` 這則訊息的請求。
fn request_with(stub: &Stub, text: &str) -> Value {
    let mut found = None;
    wait_for(&format!("含 {text} 的請求"), || {
        found = (1..=stub.received()).map(|n| stub.request(n)).find(|r| user_texts(r).iter().any(|t| t == text));
        found.is_some()
    });
    found.unwrap()
}

/// 等到行程結束；已結束但還沒回收的也算。
fn wait_ended(term: &Term, pid: i64) {
    let begun = Instant::now();
    loop {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        let state = stat.rsplit(") ").next().and_then(|rest| rest.chars().next());
        if matches!(state, None | Some('Z')) {
            return;
        }
        assert!(begun.elapsed() < STEP, "hook 還在執行（{state:?}）；畫面：\n{}", term.screen().lines().join("\n"));
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// 不必送出訊息，啟動後就執行；內容排在第一則訊息之前。
#[test]
fn runs_without_waiting_for_a_message() {
    let sb = Sandbox::new();
    sb.settings(on_start("startup", &[hook(&sb, "one", "CTX", 0)]));
    let (stub, mut term) = start(&sb);
    wait_for("hook 執行", || inputs(&sb).len() == 1);
    assert_eq!(stub.received(), 0);
    let input = inputs(&sb).remove(0);
    assert_eq!((&input["source"], &input["model"]), (&json!("startup"), &json!("stub")), "{input}");
    term.send("hello\r");
    let request = request_with(&stub, "hello");
    let texts = user_texts(&request);
    let at = texts.iter().position(|t| t == "hello").unwrap();
    assert!(start_texts(&request).len() == 1 && texts[at - 1].contains("SessionStart:startup hook success: CTX"), "{texts:#?}");
    assert_eq!(inputs(&sb).len(), 1, "送出訊息不再執行");
}

/// 第一則訊息等 hook 完成才送出，並帶有內容。
#[test]
fn the_first_message_waits_for_the_hook() {
    let sb = Sandbox::new();
    let root = sb.path("");
    let command = format!("touch '{0}/started'; until [ -e '{0}/go' ]; do sleep 0.05; done; echo CTX", root.display());
    sb.settings(on_start("*", &[json!({"type": "command", "command": command})]));
    let (stub, mut term) = start(&sb);
    wait_for("hook 開始", || root.join("started").exists());
    term.send("hello\r");
    wait_submitted(&term, "hello");
    assert_eq!(stub.received(), 0, "hook 還沒完成");
    std::fs::write(root.join("go"), "").unwrap();
    assert_eq!(start_texts(&request_with(&stub, "hello")).len(), 1);
}

/// `/clear` 之後以新的會話再執行一次；舊會話的內容不帶過去。
#[test]
fn clear_starts_a_new_session() {
    let sb = Sandbox::new();
    sb.settings(on_start("*", &[hook(&sb, "one", "CTX", 0)]));
    let (stub, mut term) = start(&sb);
    term.send("hello\r");
    term.wait_done(1);
    term.send("/clear\r");
    wait_for("第二次執行", || inputs(&sb).len() == 2);
    let ran = inputs(&sb);
    assert_eq!((&ran[0]["source"], &ran[1]["source"]), (&json!("startup"), &json!("clear")));
    assert_ne!(ran[0]["session_id"], ran[1]["session_id"]);
    term.send("world\r");
    let texts = start_texts(&request_with(&stub, "world"));
    assert!(texts.len() == 1 && texts[0].contains("SessionStart:clear hook success: CTX"), "{texts:?}");
}

/// 等待期間按 Esc：終止 hook，訊息放回輸入列；之後的訊息照常送出。
#[test]
fn esc_stops_the_hook_and_returns_the_message() {
    let sb = Sandbox::new();
    sb.settings(on_start("*", &[endless(&sb)]));
    let (stub, mut term) = start(&sb);
    wait_for("hook 開始", || sb.path("hook-pid").exists());
    let pid: i64 = std::fs::read_to_string(sb.path("hook-pid")).unwrap().trim().parse().unwrap();
    term.send("hello\r");
    wait_submitted(&term, "hello");
    assert!(alive(pid), "對照：hook 執行中");
    term.send(ESC);
    wait_ended(&term, pid);
    wait_input(&term, "hello");
    assert_eq!(stub.received(), 0);
    term.send(CTRL_U);
    term.send("normal\r");
    assert!(start_texts(&request_with(&stub, "normal")).is_empty());
}

/// exit 2 不擋下會話，理由顯示在畫面上，不送給模型。
#[test]
fn the_reason_of_a_failed_hook_is_shown() {
    let sb = Sandbox::new();
    sb.settings(on_start("*", &[hook(&sb, "one", "", 2)]));
    let (stub, mut term) = start(&sb);
    term.send("hello\r");
    let request = request_with(&stub, "hello");
    assert!(!request.to_string().contains("WHY-STDERR"), "{request}");
    wait_text(&term, "SessionStart hook failed");
    wait_text(&term, "WHY-STDERR");
}
