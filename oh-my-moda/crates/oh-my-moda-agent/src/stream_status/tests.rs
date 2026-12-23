use super::*;
use serde_json::json;

const SEC: Duration = Duration::from_secs(1);

fn start(kind: &str) -> Value {
    json!({ "type": "content_block_start", "index": 0, "content_block": { "type": kind } })
}

fn delta(kind: &str, key: &str, text: &str) -> Value {
    json!({ "type": "content_block_delta", "index": 0, "delta": { "type": kind, key: text } })
}

fn usage(output: u64) -> Value {
    json!({ "type": "message_delta", "delta": {}, "usage": { "output_tokens": output } })
}

#[test]
fn nothing_received_until_the_first_event() {
    let now = Instant::now();
    let mut s = Status::new();
    assert_eq!(s.snapshot(now), Snapshot::default());
    s.observe(&json!({ "type": "message_start" }), now);
    assert_eq!(s.snapshot(now), Snapshot { received: true, ..Default::default() });
}

#[test]
fn tokens_are_estimated_then_replaced_by_usage() {
    let now = Instant::now();
    let mut s = Status::new();
    s.observe(&delta("text_delta", "text", &"字".repeat(400)), now);
    s.observe(&delta("input_json_delta", "partial_json", "12345678"), now);
    s.observe(&delta("signature_delta", "signature", &"s".repeat(4000)), now);
    assert_eq!(s.snapshot(now).output_tokens, 102);
    s.observe(&usage(640), now);
    assert_eq!(s.snapshot(now).output_tokens, 640);
    s.finish(true, Some(640), now);
    assert_eq!(s.snapshot(now).output_tokens, 640);
    // 下一則訊息接著累加。
    s.observe(&json!({ "type": "message_start" }), now);
    s.observe(&delta("text_delta", "text", "abcd"), now);
    assert_eq!(s.snapshot(now).output_tokens, 641);
}

#[test]
fn shown_tokens_never_decrease() {
    let now = Instant::now();
    let mut s = Status::new();
    s.observe(&delta("text_delta", "text", &"x".repeat(4000)), now);
    s.observe(&usage(300), now);
    s.finish(true, Some(300), now);
    assert_eq!(s.snapshot(now).output_tokens, 1000, "估算偏高時維持原數字");
    s.observe(&json!({ "type": "message_start" }), now);
    s.observe(&usage(900), now);
    s.finish(true, Some(900), now);
    assert_eq!(s.snapshot(now).output_tokens, 1200, "之後以實際值累加");
}

#[test]
fn retry_restarts_the_message() {
    let now = Instant::now();
    let mut s = Status::new();
    s.observe(&start("thinking"), now);
    s.observe(&delta("thinking_delta", "thinking", &"x".repeat(40)), now);
    s.observe(&json!({ "type": "message_start" }), now + SEC);
    assert_eq!(s.snapshot(now + SEC), Snapshot { received: true, output_tokens: 10, thinking: None });
    s.observe(&delta("text_delta", "text", &"x".repeat(80)), now + SEC);
    assert_eq!(s.snapshot(now + SEC).output_tokens, 20);
}

#[test]
fn missing_usage_keeps_the_estimate_and_failures_do_not_count() {
    let now = Instant::now();
    let mut s = Status::new();
    s.observe(&delta("text_delta", "text", &"x".repeat(40)), now);
    s.finish(true, Some(0), now);
    assert_eq!(s.finished, 10);
    s.finish(false, None, now);
    assert_eq!(s.finished, 10);
    // 沒有串流事件的端點：結束時才知道已收到；失敗則否。
    let (mut ok, mut failed) = (Status::new(), Status::new());
    ok.finish(true, Some(5), now);
    failed.finish(false, None, now);
    assert_eq!((ok.snapshot(now).received, ok.snapshot(now).output_tokens), (true, 5));
    assert!(!failed.snapshot(now).received);
}

#[test]
fn thinking_span_is_timed_from_its_own_start() {
    let now = Instant::now();
    let mut s = Status::new();
    s.observe(&json!({ "type": "message_start" }), now);
    s.observe(&start("thinking"), now + SEC * 8);
    s.observe(&delta("thinking_delta", "thinking", "hm"), now + SEC * 9);
    assert_eq!(s.snapshot(now + SEC * 20).thinking, Some(Thinking::Active(SEC * 12)));
    s.observe(&json!({ "type": "content_block_stop", "index": 0 }), now + SEC * 43);
    s.observe(&start("text"), now + SEC * 44);
    assert_eq!(s.snapshot(now + SEC * 45).thinking, Some(Thinking::Ended { lasted: SEC * 35, ago: SEC * 2 }));
    s.observe(&start("redacted_thinking"), now + SEC * 50);
    assert_eq!(s.snapshot(now + SEC * 51).thinking, Some(Thinking::Active(SEC)));
}

#[test]
fn thinking_delta_without_block_start_and_text_ends_it() {
    let now = Instant::now();
    let mut s = Status::new();
    s.observe(&delta("thinking_delta", "thinking", "a"), now);
    s.observe(&delta("thinking_delta", "thinking", "b"), now + SEC);
    assert_eq!(s.snapshot(now + SEC * 3).thinking, Some(Thinking::Active(SEC * 3)));
    s.observe(&delta("text_delta", "text", "answer"), now + SEC * 4);
    assert_eq!(s.snapshot(now + SEC * 4).thinking, Some(Thinking::Ended { lasted: SEC * 4, ago: Duration::ZERO }));
}
