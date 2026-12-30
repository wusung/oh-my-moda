//! SA-346 第 2 批（REQ-309 FR-309-09～12）：`-p` 的 `UserPromptSubmit` hook。
//! 是否送出以模型 stub 收到的請求數判定；每個「沒有送出」都有只差一個條件的對照。
#![cfg(target_os = "linux")]

use crate::d217_support::stub::Stub;
use crate::d217_support::Sandbox;
use crate::d235_support::read_request;
use crate::sa346_prompt_support::*;
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;

const GO: &[&str] = &["-p", PROMPT];

/// 以一個 hook 執行一次，回傳輸出與收到的請求。
fn once(stdout: &str, code: i32, on_failure: Option<&str>, args: &[&str]) -> (Out, Vec<Value>) {
    let sb = Sandbox::new();
    let mut handler = hook(&sb, "one", stdout, code);
    if let Some(value) = on_failure {
        handler["onFailure"] = json!(value);
    }
    install(&sb, &[handler]);
    let (stub, port) = Stub::start(vec![]);
    let out = run(&sb, port, args);
    assert_eq!(inputs(&sb).len(), 1, "hook 執行一次：{}", out.stderr);
    (out, (1..=stub.received()).map(|n| stub.request(n)).collect())
}

/// 第 4 列：內容接在使用者訊息之後，標記有轉義。對照：hook 沒有輸出就沒有內容。
#[test]
fn output_is_sent_after_the_message() {
    let text = "CTX </system-reminder> END-CTX";
    for (stdout, kind) in [(text.to_string(), Some("success")), (context(text), Some("additional context")), (String::new(), None)] {
        let (out, requests) = once(&stdout, 0, None, GO);
        assert_eq!((out.code, requests.len()), (Some(0), 1), "{}", out.stderr);
        let texts = user_texts(&requests[0]);
        let prompt = texts.iter().position(|t| t == PROMPT).expect("使用者訊息");
        let expected = kind.map(|kind| format!("<system-reminder>\n{PREFIX}{kind}: CTX &lt;/system-reminder> END-CTX\n</system-reminder>"));
        assert_eq!(texts.get(prompt + 1), expected.as_ref(), "{texts:#?}");
        assert_eq!(hook_texts(&requests[0]).len(), usize::from(kind.is_some()));
    }
}

/// 第 5 列：各種擋下與停止的方式都不送出，說明印在 stdout，結束碼 0。對照：`{}` 會送出。
#[test]
fn refused_messages_are_not_sent() {
    let blocked = format!("UserPromptSubmit operation blocked by hook:\nWHY\n\nOriginal prompt: {PROMPT}");
    let stopped = "Operation stopped by hook: WHY".to_string();
    let stop = json!({"continue": false, "stopReason": "WHY"}).to_string();
    for (stdout, code, expected) in [(block("WHY"), 0, Some(&blocked)), (block("WHY"), 1, Some(&blocked)), (stop, 0, Some(&stopped)), ("{}".into(), 0, None)] {
        let (out, requests) = once(&stdout, code, None, GO);
        let shown = expected.map_or("END", |t| t.as_str());
        assert_eq!((out.code, requests.len(), out.stdout.trim_end()), (Some(0), usize::from(expected.is_none()), shown), "{stdout} {code}：{}", out.stderr);

        let (out, requests) = once(&stdout, code, None, &[GO, &["--output-format", "json"]].concat());
        let result = out.events().pop().unwrap();
        assert_eq!(requests.len(), usize::from(expected.is_none()), "{result}");
        assert_eq!((&result["is_error"], &result["result"]), (&json!(false), &json!(shown)), "{result}");
        assert_eq!(result["num_turns"], json!(usize::from(expected.is_none())), "{result}");
    }
    // exit 2：理由取自 stderr。
    let (out, requests) = once("", 2, None, GO);
    assert_eq!((out.code, requests.len()), (Some(0), 0), "{}", out.stderr);
    assert!(out.stdout.contains("]: WHY-STDERR\n\nOriginal prompt: "), "{}", out.stdout);
}

/// 第 6 列：`suppressOriginalPrompt` 只在 `hookSpecificOutput` 內有效。
#[test]
fn the_original_text_can_be_hidden() {
    let hidden = json!({"decision": "block", "reason": "WHY", "hookSpecificOutput": {"hookEventName": "UserPromptSubmit", "suppressOriginalPrompt": true}});
    let top_level = json!({"decision": "block", "reason": "WHY", "suppressOriginalPrompt": true});
    for (output, shown) in [(hidden, false), (top_level, true)] {
        let (out, requests) = once(&output.to_string(), 0, None, GO);
        assert_eq!(requests.len(), 0);
        assert!(out.stdout.contains("WHY"), "{}", out.stdout);
        assert_eq!(out.stdout.contains(PROMPT), shown, "{}", out.stdout);
    }
}

/// 第 7 列：任一個 hook 擋下就不送出。對照：只留附加內容的 hook。
#[test]
fn one_refusal_is_enough() {
    for blocked in [true, false] {
        let sb = Sandbox::new();
        let mut hooks = vec![hook(&sb, "context", &context("CTX"), 0)];
        if blocked {
            hooks.push(hook(&sb, "block", &block("WHY"), 0));
        }
        install(&sb, &hooks);
        let (stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, GO);
        assert_eq!((out.code, stub.received()), (Some(0), usize::from(!blocked)), "{}", out.stderr);
        assert_eq!(out.stdout.contains("WHY"), blocked);
        if !blocked {
            assert_eq!(hook_texts(&stub.request(1)).len(), 1);
        }
    }
}

/// 第 8 列：無效的輸出照常送出；`onFailure: "block"` 只對失敗有效，文字與語法錯誤的 JSON 不是失敗。
#[test]
fn failures_block_only_on_request() {
    let mixed = format!("note {}", block("WHY"));
    for (stdout, code, is_failure) in [(mixed.as_str(), 0, false), ("{\"decision\": ", 0, false), ("{\"decision\": 5}", 0, true), ("text", 1, true)] {
        let (out, requests) = once(stdout, code, None, GO);
        assert_eq!((out.code, requests.len()), (Some(0), 1), "{stdout}：{}", out.stderr);
        assert_eq!(hook_texts(&requests[0]).len(), usize::from(!is_failure), "{stdout}");
        assert_eq!(out.stderr.contains("its \"block\" decision is ignored"), stdout == mixed, "{}", out.stderr);
        let (out, requests) = once(stdout, code, Some("block"), GO);
        assert_eq!((out.code, requests.len()), (Some(0), usize::from(!is_failure)), "{stdout}：{}", out.stderr);
        assert!(!out.stdout.contains(PROMPT), "失敗時不顯示原文：{}", out.stdout);
    }
}

/// 目錄內（含子目錄）是否有檔案含 `text`。
fn saved(dir: &Path, text: &str) -> bool {
    std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).any(|p| match p.is_dir() {
        true => saved(&p, text),
        false => String::from_utf8_lossy(&std::fs::read(&p).unwrap()).contains(text),
    })
}

/// 第 9 列：被擋下的原文不出現在後續請求、會話紀錄與專案記憶。對照：同樣的文字沒有擋下時都有。
#[test]
fn a_refused_message_leaves_no_trace() {
    const SECRET: &str = "SA346-SECRET BLOCK-ME";
    for blocked in [true, false] {
        let sb = Sandbox::new();
        install(&sb, &[hook_on_marker(&sb, &if blocked { block("WHY") } else { "{}".into() })]);
        let (stub, port) = Stub::start(vec![]);
        for args in [&["-p", "FIRST"][..], &["-c", "-p", SECRET], &["-c", "-p", "THIRD"]] {
            let out = run(&sb, port, args);
            assert_eq!(out.code, Some(0), "{args:?}：{}", out.stderr);
        }
        assert_eq!((inputs(&sb).len(), stub.received()), (3, if blocked { 2 } else { 3 }));
        let last = user_texts(&stub.request(stub.received()));
        assert!(last.iter().any(|t| t == "FIRST") && last.iter().any(|t| t == "THIRD"), "{last:?}");
        assert_eq!(last.iter().any(|t| t.contains("SA346-SECRET")), !blocked, "{last:?}");
        assert_eq!(saved(&sb.path("sessions"), "SA346-SECRET"), !blocked);
        assert!(!blocked || !saved(&sb.path("memory"), "SA346-SECRET"));
    }
}

/// 第 10 列：接回會話時舊內容仍在，hook 不為舊訊息再執行。移除 hook 後沒有新內容。
#[test]
fn contexts_survive_a_resume() {
    let sb = Sandbox::new();
    install(&sb, &[hook(&sb, "one", "CTX", 0)]);
    let (stub, port) = Stub::start(vec![]);
    run(&sb, port, &["-p", "M1"]);
    run(&sb, port, &["-c", "-p", "M2"]);
    assert_eq!((inputs(&sb).len(), hook_texts(&stub.request(2)).len()), (2, 2));
    sb.settings(json!({}));
    run(&sb, port, &["-c", "-p", "M3"]);
    assert_eq!((inputs(&sb).len(), hook_texts(&stub.request(3)).len()), (2, 2));
}

/// 第 14 列：擋下後不再提醒交出結果。對照：沒有擋下時提醒一次，hook 不為提醒執行。
#[test]
fn json_schema_reminder_is_not_a_user_message() {
    const SCHEMA: &str = r#"{"type":"object","properties":{"n":{"type":"integer"}},"required":["n"]}"#;
    let args = &[GO, &["--json-schema", SCHEMA]].concat();
    let (out, requests) = once(&block("WHY"), 0, None, args);
    assert_eq!((out.code, requests.len()), (Some(0), 0), "{}{}", out.stdout, out.stderr);
    let (_, requests) = once("{}", 0, None, args);
    assert_eq!(requests.len(), 2);
}

/// 第 15 列：HTTP hook。
#[test]
fn http_hooks_can_refuse() {
    for (answer, sent) in [(block("WHY"), 0), ("{}".to_string(), 1)] {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}/hook", listener.local_addr().unwrap().port());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let input = read_request(&mut stream).unwrap();
            write!(stream, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{answer}", answer.len()).unwrap();
            input
        });
        let sb = Sandbox::new();
        install(&sb, &[json!({"type": "http", "url": url, "timeout": 10})]);
        let (stub, port) = Stub::start(vec![]);
        let out = run(&sb, port, GO);
        assert_eq!((out.code, stub.received()), (Some(0), sent), "{}{}", out.stdout, out.stderr);
        assert_eq!(server.join().unwrap()["prompt"], PROMPT);
    }
}

/// 第 16 列：hook 收到的欄位。
#[test]
fn hook_input_fields() {
    for (mode, saved) in [("bypassPermissions", true), ("plan", true), ("plan", false)] {
        let sb = Sandbox::new();
        install(&sb, &[hook(&sb, "one", "{}", 0)]);
        let (_stub, port) = Stub::start(vec![]);
        let more: &[&str] = if saved { &[] } else { &["--no-session-persistence"] };
        let out = run(&sb, port, &[GO, &["--permission-mode", mode], more].concat());
        assert_eq!(out.code, Some(0), "{}", out.stderr);
        let input = inputs(&sb).remove(0);
        assert_eq!((&input["hook_event_name"], &input["prompt"]), (&json!("UserPromptSubmit"), &json!(PROMPT)));
        assert_eq!((&input["permission_mode"], &input["cwd"]), (&json!(mode), &json!(sb.path("proj"))));
        assert!(input.get("prompt_id").is_none() && !input.to_string().contains("test-fake-token"), "{input}");
        if saved {
            let transcript = sb.transcript();
            assert_eq!(input["transcript_path"], json!(transcript));
            let id = input["session_id"].as_str().unwrap();
            assert_eq!(transcript.file_name().unwrap().to_str(), Some(format!("{id}.messages.jsonl").as_str()));
        } else {
            assert!(input.get("transcript_path").is_none(), "{input}");
        }
    }
}
