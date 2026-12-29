//! D-159：`/output-style` 切換後立即套用到目前會話（不需重新啟動）。
//!
//! 用 `d214_support::Term`、`d217_support::{Sandbox, stub}`，寫法照 `sa355_bash_rules.rs`。
#![cfg(target_os = "linux")]

use crate::d214_support::Term;
use crate::d217_support::stub::{text, Reply, Stub};
use crate::d217_support::Sandbox;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

const SIZE: (u16, u16) = (100, 40);

/// 每個回合模型都回 `doneN` 文字，不送工具呼叫。
fn turns(n: usize) -> Vec<Reply> {
    (0..n)
        .flat_map(|i| [Reply::Json(vec![text(&format!("done{i}"))])])
        .collect()
}

/// 啟動互動行程；`n` 為預期模型請求數。
fn launch(sb: &Sandbox, n: usize) -> (Term, Arc<Stub>) {
    let (stub, port) = Stub::start(turns(n));
    let mut cmd = sb.command(port, &["--interactive"]);
    (Term::spawn(cmd, SIZE), stub)
}

/// 第一則系統訊息的內容（system prompt）。
fn system_of(body: &Value) -> String {
    let msgs = body["messages"].as_array().unwrap();
    let sys = msgs.iter().find(|m| m["role"] == "system").expect("缺 system 訊息");
    sys["content"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// 使用者訊息內容清單（斜線命令不得出現在這裡）。
fn user_messages(body: &Value) -> Vec<String> {
    body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["role"] == "user")
        .filter_map(|m| m["content"].as_str().map(str::to_string))
        .collect()
}

fn settings_local(sb: &Sandbox) -> Value {
    let p: PathBuf = sb.path("proj/.claude/settings.local.json");
    let content = std::fs::read_to_string(&p).expect("settings.local.json 應存在");
    serde_json::from_str(&content).expect("settings.local.json 應是合法 JSON")
}

/// 發送訊息並等待模型回覆文字出現，回傳第 `req_no` 個模型請求。
fn ask(term: &mut Term, stub: &Stub, msg: &str, expect: &str, req_no: usize) -> Value {
    term.send(msg);
    term.wait("模型回覆", |s| s.lines().iter().any(|l| l.contains(expect)));
    stub.request(req_no)
}

/// 發送斜線命令並等待確認訊息出現。
fn slash(term: &mut Term, cmd: &str, expect: &str) {
    term.send(cmd);
    term.wait("斜線命令確認", |s| s.lines().iter().any(|l| l.contains(expect)));
}

#[test]
fn output_style_applies_immediately() {
    let sb = Sandbox::new();
    // 3 個請求：default / concise / default
    let (mut term, stub) = launch(&sb, 3);

    // 1. 第一則訊息：system 不含 Output style (Concise)
    let body = ask(&mut term, &stub, "go\r", "done0", 1);
    assert!(!system_of(&body).contains("Output style (Concise)"), "首個請求不應套用 Concise：{}", system_of(&body));
    assert!(!user_messages(&body).iter().any(|m| m.starts_with("/output-style")), "/output-style 不得送給模型：{body:#}");

    // 2. 切換 concise，再送一則：system 含 Concise；設定檔寫入 Concise
    slash(&mut term, "/output-style concise\r", "Output style switched to concise");
    let body = ask(&mut term, &stub, "go again\r", "done1", 2);
    assert!(system_of(&body).contains("Output style (Concise)"), "切換後應套用 Concise：{}", system_of(&body));
    assert_eq!(settings_local(&sb)["outputStyle"], "Concise", "設定檔應寫入 Concise");

    // 3. 切回 default，再送一則：system 不含 Concise；設定檔寫入 Default
    slash(&mut term, "/output-style default\r", "Output style switched to default");
    let body = ask(&mut term, &stub, "go third\r", "done2", 3);
    assert!(!system_of(&body).contains("Output style (Concise)"), "切回 Default 後不應含 Concise：{}", system_of(&body));
    assert_eq!(settings_local(&sb)["outputStyle"], "Default", "設定檔應寫回 Default");

    // 模型只收到 3 個請求
    assert_eq!(stub.received(), 3, "模型應只收到 3 個請求，實際 {}", stub.received());
}

#[test]
fn output_style_unknown_keeps_current() {
    let sb = Sandbox::new();
    // 預設風格即 Default；nosuch 不應改變，再送一則仍是 Default（不含 Concise）
    let (mut term, stub) = launch(&sb, 2);

    let body = ask(&mut term, &stub, "go\r", "done0", 1);
    assert!(!system_of(&body).contains("Output style (Concise)"), "首個請求不應含 Concise");

    // 無效風格：模式不變，錯誤訊息
    slash(&mut term, "/output-style nosuch\r", "Unknown output style: nosuch");

    // 再送一則：仍是 Default（不含 Concise）
    let body = ask(&mut term, &stub, "go again\r", "done1", 2);
    assert!(!system_of(&body).contains("Output style (Concise)"), "nosuch 後風格應不變：{}", system_of(&body));
    assert_eq!(settings_local(&sb)["outputStyle"], "Default", "設定檔應維持 Default");
}
