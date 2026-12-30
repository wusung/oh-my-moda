//! SA-031 第 2 批（REQ-031 FR-031-01、03～05）：`--input-format` 的錯誤輸入、失敗的回合與中斷。
#![cfg(unix)]

use crate::sa031_support::{user, Host, Reply};
use serde_json::json;
use std::process::Stdio;

const SESSION: &str = "31313131-3131-4131-8131-313131313132";

/// AC-031-03、04：旗標的錯誤在送出請求之前以 1 結束；對照組為有效的 `text`。
#[test]
fn flag_values_and_combinations() {
    let value = |v: &str| format!("error: option '--input-format <format>' argument '{v}' is invalid. Allowed choices are text, stream-json.");
    let requires = "Error: --input-format=stream-json requires output-format=stream-json.".to_string();
    let cases: [(&[&str], String); 6] = [
        (&["-p", "go", "--input-format", "yaml"], value("yaml")),
        (&["-p", "go", "--input-format", "TEXT", "--output-format", "yaml"], value("TEXT")),
        (&["--input-format", "yaml"], value("yaml")),
        (&["-p", "--input-format", "stream-json", "--output-format", "json"], requires.clone()),
        (&["-p", "--input-format", "stream-json"], requires.clone()),
        (&["--input-format", "stream-json"], requires),
    ];
    let host = Host::new(vec![]);
    for (args, expected) in cases {
        let out = host.command(args).stdin(Stdio::null()).output().unwrap();
        assert_eq!((out.status.code(), String::from_utf8_lossy(&out.stderr).trim()), (Some(1), expected.as_str()), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
    }
    assert!(host.requests().is_empty());

    let out = host.command(&["-p", "go", "--input-format", "text"]).stdin(Stdio::null()).output().unwrap();
    assert_eq!((out.status.code(), host.conversations()), (Some(0), vec![vec!["go".to_string()]]));
}

/// AC-031-08：無法解析的內容以 1 結束，不送出請求。
#[test]
fn malformed_input_stops_before_any_request() {
    let role = r#"{"type":"user","message":{"role":"assistant","content":"x"}}"#;
    let cases = [
        ("not json\n", "Error parsing streaming input line (type=unknown, 8 chars): SyntaxError"),
        ("{\"type\": \"user\", \"message\": {\"", "Error parsing streaming input line (type=user, 30 chars): SyntaxError"),
        ("null\n", "Error parsing streaming input line (type=unknown, 4 chars): TypeError"),
        (role, "Error: Expected message role 'user', got 'assistant'"),
    ];
    let host = Host::new(vec![]);
    for (input, expected) in cases {
        let done = host.run(&[], input);
        assert_eq!((done.code, done.events.len()), (Some(1), 0), "{input}：{}", done.stderr);
        assert!(done.stderr.lines().any(|l| l == expected), "{input}：{}", done.stderr);
    }
    assert!(host.requests().is_empty());
}

/// AC-031-09：沒有訊息時不輸出，以 0 結束。
#[test]
fn input_without_messages_is_not_an_error() {
    let host = Host::new(vec![]);
    for input in ["", "\n  \n", "{\"type\":\"foo\"}\n"] {
        let done = host.run(&[], input);
        assert_eq!((done.code, done.events.len()), (Some(0), 0), "{input:?}：{}", done.stderr);
    }
    assert!(host.requests().is_empty());
}

/// 回合進行中收到有誤的一行：立即結束，不等模型，也不輸出 `result`；會話仍可接回。
#[test]
fn a_bad_line_ends_a_running_turn() {
    let host = Host::new(vec![Reply::Held("R1"), Reply::Say("R2")]);
    let mut session = host.start(&["--session-id", SESSION]);
    session.write(&user("M1"));
    session.wait("第一個請求", |_| host.requests().len() == 1);
    session.write("not json\n");
    let done = session.ended(); // 模型還沒有回覆，stdin 也還開著
    assert_eq!((done.code, done.of("result").len()), (Some(1), 0), "{}", done.stderr);
    assert!(done.stderr.contains("(type=unknown, 8 chars): SyntaxError"), "{}", done.stderr);

    let done = host.run(&["--resume", SESSION], &user("M2"));
    assert_eq!((done.code, done.answers()), (Some(0), vec!["R2".to_string()]), "{}", done.stderr);
    let texts = &host.conversations()[1];
    assert!(texts.first().unwrap() == "M1" && texts.last().unwrap() == "M2", "{texts:?}");
}

/// 失敗的回合不影響後面的訊息；結束碼依最後一個回合。
#[test]
fn the_last_turn_decides_the_exit_code() {
    for (replies, errors, code) in [
        (vec![Reply::Fail, Reply::Say("R2")], [true, false], 0),
        (vec![Reply::Say("R1"), Reply::Fail], [false, true], 1),
    ] {
        let host = Host::new(replies);
        let mut session = host.start(&[]);
        for n in 1..=2 {
            session.write(&user(format!("M{n}")));
            session.wait_results(n);
        }
        let done = session.finish();
        let seen: Vec<bool> = done.of("result").iter().map(|r| r["is_error"] == true).collect();
        assert_eq!((done.code, seen, done.inits(), host.requests().len()), (Some(code), errors.to_vec(), 2, 2), "{}", done.stderr);
    }
}

/// AC-034-07：達到花費上限後，後面的訊息直接回報錯誤，不送出請求。
#[test]
fn messages_after_the_budget_is_spent_fail_without_a_request() {
    let host = Host::new(vec![]);
    let done = host.run(&["--max-budget-usd", "0.0001"], &(user("M1") + &user("M2")));
    let results = done.of("result");
    assert_eq!((done.code, results.len(), host.requests().len()), (Some(1), 2, 1), "{}", done.stderr);
    assert!(results.iter().all(|r| r["subtype"] == "error_max_budget_usd"), "{results:?}");

    let host = Host::new(vec![]);
    let done = host.run(&["--max-budget-usd", "100"], &(user("M1") + &user("M2")));
    assert_eq!((done.code, host.requests().len()), (Some(0), 2), "{}", done.stderr);
}

/// 只有空白或含有圖片的訊息不送給模型，並以 `result` 說明；之後的訊息照常處理。
#[test]
fn blank_and_image_messages_are_reported() {
    let host = Host::new(vec![]);
    let image = json!([{"type": "text", "text": "SEE"}, {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": ""}}]);
    let done = host.run(&[], &(user("  \n") + &user(image) + &user("M1")));
    let results = done.of("result");
    assert_eq!((done.code, results.len(), host.conversations()), (Some(0), 3, vec![vec!["M1".to_string()]]), "{}", done.stderr);
    assert!(results[0]["is_error"] == false && done.answers()[0].starts_with("Blank prompt"), "{}", results[0]);
    assert!(results[1]["is_error"] == true && done.answers()[1].contains("'image'"), "{}", results[1]);
}

/// 控制請求回覆不支援，主控端不會一直等待。
#[test]
fn control_requests_are_refused() {
    let host = Host::new(vec![]);
    let request = json!({"type": "control_request", "request_id": "r1", "request": {"subtype": "initialize"}});
    let done = host.run(&[], &format!("{request}\n"));
    let replies = done.of("control_response");
    assert_eq!((done.code, replies.len(), done.events.len()), (Some(0), 1, 1), "{}", done.stderr);
    assert_eq!((&replies[0]["response"]["request_id"], &replies[0]["response"]["subtype"]), (&json!("r1"), &json!("error")));
}

/// 沒有進行中的回合時，SIGINT 以最後一個回合的結束碼結束；對照：SIGTERM 仍以訊號結束。
#[test]
fn signals_between_turns_end_the_run() {
    for (signal, reply, code) in [
        (libc::SIGINT, Reply::Say("R1"), Some(0)),
        (libc::SIGINT, Reply::Fail, Some(1)),
        (libc::SIGTERM, Reply::Say("R1"), None),
    ] {
        let host = Host::new(vec![reply]);
        let mut session = host.start(&[]);
        session.write(&user("M1"));
        session.wait_results(1);
        session.signal(signal);
        let done = session.ended();
        assert_eq!((done.code, done.of("result").len()), (code, 1), "{signal}：{}", done.stderr);
    }
}

/// SIGINT 中止進行中的回合並結束，不處理排隊中的訊息。
#[test]
fn sigint_ends_the_run() {
    let host = Host::new(vec![Reply::Held("R1")]);
    let mut session = host.start(&[]);
    session.write(&user("M1"));
    session.wait("第一個請求", |_| host.requests().len() == 1);
    session.write(&user("M2"));
    session.sync();
    session.interrupt();
    let done = session.ended();
    let results = done.of("result");
    assert_eq!((done.code, results.len(), host.requests().len()), (Some(1), 1, 1), "{}", done.stderr);
    assert_eq!((&results[0]["subtype"], &results[0]["is_error"]), (&json!("error_during_execution"), &json!(true)));
}
