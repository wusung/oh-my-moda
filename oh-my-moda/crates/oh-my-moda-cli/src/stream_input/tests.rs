use super::*;
use std::io::Cursor;
use std::sync::Mutex;
use std::time::Duration;

fn user_line(content: Value) -> String {
    json!({"type": "user", "message": {"role": "user", "content": content}}).to_string()
}

fn content(line: &str) -> Content {
    match parse(line) {
        Line::User(message) => message.content,
        other => panic!("{other:?}"),
    }
}

fn invalid(line: &str) -> String {
    match parse(line) {
        Line::Invalid(reason) => reason,
        other => panic!("{other:?}"),
    }
}

fn text(texts: &[&str]) -> Content {
    Content::Text(texts.iter().map(|t| t.to_string()).collect())
}

/// 內容已全部讀完的輸入。
async fn loaded(lines: &[String]) -> Arc<StreamInput> {
    let input = StreamInput::start(Cursor::new(lines.join("\n")), |_| {});
    input.wait(|s| s.ended).await;
    input
}

fn turn(next: Next) -> Vec<String> {
    match next {
        Next::Turn(messages) => texts(&messages),
        other => panic!("{other:?}"),
    }
}

#[test]
fn user_content_is_kept_as_is() {
    assert_eq!(content(&user_line(json!(" M1\n"))), text(&[" M1\n"]));
    assert_eq!(content(&user_line(json!([{"type": "text", "text": "A"}, {"type": "text", "text": "B"}]))), text(&["A", "B"]));
    assert_eq!(content(&format!("\u{feff}{}\r\n", user_line(json!("M1")))), text(&["M1"]));
}

#[test]
fn empty_blank_and_unsupported_content() {
    for empty in [json!(""), json!([]), json!(null)] {
        assert_eq!(content(&user_line(empty)), text(&[NO_CONTENT]));
    }
    assert_eq!(content(r#"{"type":"user","message":{"role":"user"}}"#), text(&[NO_CONTENT]));
    assert_eq!(content(&user_line(json!("  \n"))), Content::Blank);
    let image = json!([{"type": "text", "text": "A"}, {"type": "image", "source": {}}]);
    assert_eq!(content(&user_line(image)), Content::Unsupported("image".into()));
    assert_eq!(content(&user_line(json!([5]))), Content::Unsupported("unknown".into()));
}

/// 預期值為 Claude Code 2.1.358 的實際輸出。
#[test]
fn malformed_lines_report_the_type_and_length() {
    for (line, kind, chars, error) in [
        ("not json", "unknown", 8, "SyntaxError"),
        ("null", "unknown", 4, "TypeError"),
        (r#"{"type": "user", "message": {""#, "user", 30, "SyntaxError"),
        (r#"{"message":{"content":[{"type":"text","text":"#, "text", 45, "SyntaxError"),
        (r#"{"type":"a b<c", x"#, "unknown", 18, "SyntaxError"),
        ("{\"type\":\"中😀\", x", "unknown", 16, "SyntaxError"),
    ] {
        assert_eq!(invalid(line), format!("Error parsing streaming input line (type={kind}, {chars} chars): {error}"));
    }
}

#[test]
fn a_user_line_needs_the_user_role_and_usable_content() {
    for (message, role) in [(r#"{"role":"assistant","content":"x"}"#, "assistant"), (r#"{"content":"x"}"#, "undefined"), ("null", "undefined"), (r#""M1""#, "undefined")] {
        let line = format!(r#"{{"type":"user","message":{message}}}"#);
        assert_eq!(invalid(&line), format!("Error: Expected message role 'user', got '{role}'"));
    }
    assert!(invalid(r#"{"type":"user"}"#).contains("got 'undefined'"));
    assert!(invalid(&user_line(json!(5))).contains("message content"));
}

#[test]
fn other_lines_are_ignored() {
    for line in ["", "   ", "\r\n", "123", "\"abc\"", "[]", "{}", r#"{"type":"foo"}"#, r#"{"type":"keep_alive"}"#, r#"{"type":"control_request"}"#] {
        assert_eq!(parse(line), Line::Ignored, "{line:?}");
    }
}

#[test]
fn control_requests_are_answered() {
    let Line::Control(reply) = parse(r#"{"type":"control_request","request_id":"r1","request":{"subtype":"initialize"}}"#) else { panic!() };
    assert_eq!(reply["type"], "control_response");
    assert_eq!((&reply["response"]["subtype"], &reply["response"]["request_id"]), (&json!("error"), &json!("r1")));
    assert_eq!(reply["response"]["error"], "Unsupported control request subtype: initialize");
}

#[test]
fn replay_keeps_the_uuid_and_the_message() {
    let line = json!({"type": "user", "uuid": "u1", "session_id": "other", "message": {"role": "user", "content": "M1"}}).to_string();
    let Line::User(message) = parse(&line) else { panic!() };
    let event = message.replay_event("mine");
    assert_eq!((&event["uuid"], &event["session_id"], &event["isReplay"]), (&json!("u1"), &json!("mine"), &json!(true)));
    assert_eq!(event["message"], json!({"role": "user", "content": "M1"}));
}

/// 第一則自成一個回合；之後排隊中的一般訊息合併，命令與無法送出的訊息各自成一個回合。
#[tokio::test]
async fn queued_messages_are_merged_after_a_turn() {
    let lines: Vec<String> = ["M1", "M2", "M3", "/x", "M4"].iter().map(|m| user_line(json!(m))).collect();
    let image = user_line(json!([{"type": "image"}]));
    let input = loaded(&[lines, vec![image, user_line(json!("M5"))]].concat()).await;
    assert_eq!(turn(input.next(false).await), ["M1"]);
    assert_eq!(turn(input.next(true).await), ["M2", "M3"]);
    assert_eq!(turn(input.next(true).await), ["/x"]);
    assert_eq!(turn(input.next(true).await), ["M4"]);
    assert!(matches!(input.next(true).await, Next::Turn(m) if m.len() == 1 && m[0].content == Content::Unsupported("image".into())));
    assert_eq!(turn(input.next(true).await), ["M5"]);
    assert_eq!(input.next(true).await, Next::End);
}

#[tokio::test]
async fn plain_messages_join_the_running_turn_and_commands_wait() {
    let input = loaded(&["M1", "/x", "M2"].map(|m| user_line(json!(m)))).await;
    assert_eq!(texts(&input.take_plain()), ["M1", "M2"]);
    assert_eq!(turn(input.next(true).await), ["/x"]);
}

/// 有誤的一行優先於排隊中的訊息，之後的內容不再讀取。
#[tokio::test]
async fn a_bad_line_wins_over_queued_messages() {
    let input = loaded(&[user_line(json!("M1")), "not json".into(), user_line(json!("M2"))]).await;
    assert!(matches!(input.next(false).await, Next::Invalid(_)));
    assert!(input.invalid().await.contains("8 chars"));
    assert_eq!(texts(&input.take_plain()), ["M1"]);
}

/// 不等 EOF；沒有換行的最後一行也算一則；控制請求的回覆交給 `reply`。
#[tokio::test]
async fn lines_are_delivered_before_the_end() {
    let (reader, mut writer) = std::io::pipe().unwrap();
    let replies = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&replies);
    let input = StreamInput::start(reader, move |event| seen.lock().unwrap().push(event));
    let write = |w: &mut std::io::PipeWriter, text: &str| std::io::Write::write_all(w, text.as_bytes()).unwrap();
    let limit = Duration::from_secs(20);

    write(&mut writer, &format!("{}\n{}\n", json!({"type": "control_request", "request_id": "r"}), user_line(json!("M1"))));
    assert_eq!(turn(tokio::time::timeout(limit, input.next(false)).await.unwrap()), ["M1"]);
    assert_eq!(replies.lock().unwrap().len(), 1);
    assert!(tokio::time::timeout(Duration::from_millis(200), input.next(true)).await.is_err(), "還沒有訊息也沒有結束");

    write(&mut writer, &user_line(json!("M2")));
    drop(writer);
    assert_eq!(turn(tokio::time::timeout(limit, input.next(true)).await.unwrap()), ["M2"]);
    assert_eq!(input.next(true).await, Next::End);
    assert!(tokio::time::timeout(Duration::from_millis(200), input.invalid()).await.is_err(), "正常結束不是錯誤");
}
