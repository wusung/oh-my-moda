//! SA-346 第 2 批（REQ-309）：stream-json 輸出與輸入的 `UserPromptSubmit` hook。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use crate::sa031_support::{said, user, Host, Reply};
use crate::sa346_prompt_support::*;
use serde_json::{json, Value};

const STREAM: &[&str] = &["-p", PROMPT, "--output-format", "stream-json", "--verbose"];

fn kinds(events: &[Value]) -> Vec<&str> {
    events.iter().map(|e| e["subtype"].as_str().or(e["type"].as_str()).unwrap()).collect()
}

/// 第 11 列：擋下時的事件。對照：沒有擋下就沒有；`systemMessage` 另有 `notice` 事件。
#[test]
fn stream_json_reports_the_refusal() {
    let refusal = format!("UserPromptSubmit operation blocked by hook:\nWHY\n\nOriginal prompt: {PROMPT}");
    let note = json!({"systemMessage": "NOTE"}).to_string();
    for (stdout, sent, expected) in [
        (block("WHY"), 0, vec![("warning".to_string(), refusal.clone())]),
        (note, 1, vec![("notice".to_string(), "UserPromptSubmit says: NOTE".to_string())]),
        ("{}".to_string(), 1, vec![]),
    ] {
        let sb = Sandbox::new();
        install(&sb, &[hook(&sb, "one", &stdout, 0)]);
        let (stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, STREAM);
        let events = out.events();
        assert_eq!((out.code, stub.received()), (Some(0), sent), "{}", out.stderr);
        assert_eq!(informational(&events), expected, "{}", out.stdout);
        assert!(events.iter().all(|e| e["session_id"] == events[0]["session_id"]), "{}", out.stdout);
        let result = events.last().unwrap();
        assert_eq!((&result["is_error"], &result["num_turns"]), (&json!(false), &json!(sent)), "{result}");
        if sent == 0 {
            assert_eq!(kinds(&events), ["init", "informational", "success"]);
            assert_eq!(result["result"], json!(refusal));
        }
    }
}

/// 第 11 列：`init` 在 hook 執行之前輸出，hook 結束前不送出請求。
#[test]
fn init_comes_before_the_hook_finishes() {
    let host = Host::new(vec![Reply::Say("R1")]);
    let root = host.sandbox.path("");
    let command = format!("echo x > '{0}/started'; until [ -e '{0}/go' ]; do sleep 0.05; done; echo CTX", root.display());
    install(&host.sandbox, &[json!({"type": "command", "command": command})]);
    let mut session = host.start(&[]);
    session.write(&user("M1"));
    session.wait("hook 開始", |_| root.join("started").exists());
    session.wait("init", |s| s.events("system").iter().any(|e| e["subtype"] == "init"));
    assert!(host.requests().is_empty(), "hook 還沒結束");
    std::fs::write(root.join("go"), "").unwrap();
    let done = session.finish();
    assert_eq!((done.code, done.answers()), (Some(0), vec!["R1".to_string()]), "{}", done.stderr);
    assert_eq!(hook_texts(&host.requests()[0]).len(), 1);
}

/// 第 12 列：只擋下其中一則，下一則照常；對照：都不擋。
#[test]
fn the_next_message_still_runs() {
    for blocked in [true, false] {
        let host = Host::new(vec![]);
        install(&host.sandbox, &[hook_on_marker(&host.sandbox, &if blocked { block("WHY") } else { "{}".into() })]);
        let done = host.run(&[], &(user("BLOCK-ME-1") + &user("M2")));
        let sent = host.conversations();
        assert_eq!((done.code, done.answers().len(), done.inits()), (Some(0), 2, 2), "{}", done.stderr);
        assert_eq!(sent.len(), if blocked { 1 } else { 2 }, "{sent:?}");
        assert_eq!(sent.last().unwrap().iter().any(|t| t == "BLOCK-ME-1"), !blocked, "{sent:?}");
        assert_eq!(sent.last().unwrap().last().unwrap(), "M2");
        assert_eq!(informational(&done.events).len(), usize::from(blocked));
    }
}

/// 合併成一個回合的兩則訊息分別檢查，只送出沒有被擋下的。
#[test]
fn merged_messages_are_checked_one_by_one() {
    let host = Host::new(vec![Reply::Held("R1")]);
    install(&host.sandbox, &[hook_on_marker(&host.sandbox, &block("WHY"))]);
    let mut session = host.start(&[]);
    session.write(&user("M1"));
    session.wait("第一個請求", |_| host.requests().len() == 1);
    session.write(&(user("BLOCK-ME-2") + &user("M3")));
    session.sync();
    host.release();
    let done = session.finish();
    let sent = host.conversations();
    assert_eq!((done.code, sent.len(), done.answers().len()), (Some(0), 2, 2), "{sent:?} {}", done.stderr);
    assert_eq!(sent[1], ["M1", "R1", "M3"]);
    assert_eq!((inputs(&host.sandbox).len(), informational(&done.events).len()), (3, 1));
}

/// 第 13 列：工具執行期間送達的訊息。對照：沒有擋下時併入同一回合，附加內容接在它之後。
#[test]
fn a_message_during_a_tool_call_is_checked() {
    for (output, sent) in [(block("WHY"), false), (context("CTX"), true)] {
        let wait = json!({"command": "until [ -e go ]; do sleep 0.05; done; echo TOOL-DONE"});
        let host = Host::new(vec![Reply::Call("bash", wait), Reply::Say("R1")]);
        install(&host.sandbox, &[hook_on_marker(&host.sandbox, &output)]);
        let mut session = host.start(&["--permission-mode", "bypassPermissions"]);
        session.write(&user("M1"));
        session.wait("工具呼叫", |s| !s.events("assistant").is_empty());
        session.write(&user("BLOCK-ME-2"));
        session.sync();
        std::fs::write(host.sandbox.path("proj/go"), "").unwrap();
        let done = session.finish();
        let requests = host.requests();
        assert_eq!((done.code, requests.len(), done.answers()), (Some(0), 2, vec!["R1".to_string()]), "{}", done.stderr);
        assert!(requests[1].to_string().contains("TOOL-DONE"));
        assert_eq!(said(&requests[1]).iter().any(|t| t.ends_with("BLOCK-ME-2")), sent, "{:?}", said(&requests[1]));
        assert_eq!(hook_texts(&requests[1]).len(), usize::from(sent));
        assert_eq!(informational(&done.events).len(), usize::from(!sent), "{:?}", done.events);
        assert_eq!(inputs(&host.sandbox).len(), 2);
    }
}

/// 檢查期間按 Ctrl+C：訊息不送出，ommd 結束。
#[test]
fn an_interrupt_during_the_check_sends_nothing() {
    let host = Host::new(vec![]);
    let started = host.sandbox.path("").join("started");
    install(&host.sandbox, &[json!({"type": "command", "command": format!("echo x > '{}'; sleep 30", started.display())})]);
    let mut session = host.start(&[]);
    session.write(&user("M1"));
    session.wait("hook 開始", |_| started.exists());
    session.interrupt();
    session.ended();
    assert!(host.requests().is_empty());
}
