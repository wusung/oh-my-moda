//! D-159：`/output-style` 切換後，下一則訊息就套用，不需重新啟動。在 PTY 上執行真正的 ommd，模型是本機 stub。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::Value;
use std::sync::Arc;

const SIZE: (u16, u16) = (100, 40);
const CONCISE: &str = "Output style (Concise)";

fn launch(sb: &Sandbox, turns: usize) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start((0..turns).map(|i| Reply::Json(vec![text(&format!("END{i}"))])).collect());
    (Term::start(sb, port, SIZE, &[]), stub)
}

/// 送出第 `turn` 則訊息，等回合結束，回傳這次請求。
fn ask(term: &mut Term, stub: &Stub, turn: usize) -> Value {
    term.send("go\r");
    term.wait_done(turn);
    assert_eq!(stub.received(), turn, "每則訊息一個請求");
    stub.request(turn)
}

fn slash(term: &mut Term, command: &str, reply: &str) {
    term.send(&format!("{command}\r"));
    term.wait(reply, |s| s.lines().iter().any(|l| l.contains(reply)));
}

fn concise(request: &Value) -> bool {
    request.to_string().contains(CONCISE)
}

fn saved(sb: &Sandbox) -> Value {
    let text = std::fs::read_to_string(sb.path("proj/.claude/settings.local.json")).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["outputStyle"].clone()
}

#[test]
fn output_style_applies_to_the_next_message() {
    let sb = Sandbox::new();
    let (mut term, stub) = launch(&sb, 3);
    assert!(!concise(&ask(&mut term, &stub, 1)), "預設風格");
    slash(&mut term, "/output-style concise", "Output style switched to Concise");
    assert_eq!(saved(&sb), "Concise");
    assert!(concise(&ask(&mut term, &stub, 2)), "切換後立即套用");
    slash(&mut term, "/output-style default", "Output style switched to Default");
    assert_eq!(saved(&sb), "Default");
    let last = ask(&mut term, &stub, 3);
    assert!(!concise(&last), "切回預設風格");
    assert!(!last["messages"].to_string().contains("/output-style"), "指令不送給模型：{last:#}");
}

/// 未知風格、列出風格與其他指令都不改變目前的風格。
#[test]
fn other_commands_keep_the_current_style() {
    let sb = Sandbox::new();
    let (mut term, stub) = launch(&sb, 1);
    slash(&mut term, "/output-style concise", "Output style switched to Concise");
    slash(&mut term, "/output-style nosuch", "Unknown output style: nosuch");
    slash(&mut term, "/output-style", "* Concise");
    slash(&mut term, "/permission-mode", "Current permission mode: Manual");
    assert_eq!(saved(&sb), "Concise");
    assert!(concise(&ask(&mut term, &stub, 1)));
}
