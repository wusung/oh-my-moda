use super::{AnthropicStream, MAX_THINKING_BYTES};
use crate::anthropic::sse::SseAccumulator;
use crate::chat_completions::protocol::Decoder;
use crate::traits::Generation;
use serde_json::{Value, json};

fn run(events: &[Value]) -> (AnthropicStream, Result<Generation, String>) {
    let mut stream = AnthropicStream::new("p/m");
    let mut acc = SseAccumulator::default();
    for event in events {
        for out in stream.feed(event) {
            if let Err(error) = acc.feed_line(&format!("data: {out}"), &mut |_| {}) {
                return (stream, Err(error.to_string()));
            }
        }
    }
    (stream, acc.finish(1000).map_err(|e| e.to_string()))
}

fn start(index: Value, block: Value) -> Value {
    json!({"type": "content_block_start", "index": index, "content_block": block})
}

fn delta(index: u64, delta: Value) -> Value {
    json!({"type": "content_block_delta", "index": index, "delta": delta})
}

fn streamed() -> Vec<Value> {
    vec![
        json!({"type": "message_start", "message": {"usage": {"input_tokens": 100, "cache_read_input_tokens": 900, "output_tokens": 1}}}),
        start(json!(0), json!({"type": "thinking", "thinking": "", "signature": "", "extra": 7})),
        delta(0, json!({"type": "thinking_delta", "thinking": "hmm"})),
        delta(0, json!({"type": "signature_delta", "signature": "sig"})),
        start(json!(1), json!({"type": "redacted_thinking", "data": "enc"})),
        start(json!(2), json!({"type": "text", "text": ""})),
        delta(2, json!({"type": "text_delta", "text": "hello"})),
        start(json!(3), json!({"type": "tool_use", "id": "t1", "name": "f", "input": {}})),
        delta(3, json!({"type": "input_json_delta", "partial_json": "{\"a\":1}"})),
        json!({"type": "message_delta", "delta": {"stop_reason": "tool_use"}, "usage": {"output_tokens": 50}}),
        json!({"type": "message_stop"}),
    ]
}

fn whole() -> Value {
    json!({"type": "message", "id": "i", "model": "m", "stop_reason": "tool_use",
        "usage": {"input_tokens": 100, "cache_read_input_tokens": 900, "output_tokens": 50},
        "content": [
            {"type": "thinking", "thinking": "hmm", "signature": "sig", "extra": 7},
            {"type": "redacted_thinking", "data": "enc"},
            {"type": "text", "text": "hello"},
            {"type": "tool_use", "id": "t1", "name": "f", "input": {"a": 1}},
        ]})
}

#[test]
fn sa370_streamed_and_whole_responses_decode_alike() {
    let (mut a, streamed) = run(&streamed());
    let (mut b, whole) = run(&[whole()]);
    let (streamed, whole) = (streamed.unwrap(), whole.unwrap());
    for generation in [&streamed, &whole] {
        let usage = generation.usage.unwrap();
        assert_eq!((usage.input_tokens, usage.cache_read_input_tokens, usage.output_tokens), (100, 900, 50));
        assert_eq!((generation.text.as_str(), generation.tool_calls[0].args["a"].as_u64()), ("hello", Some(1)));
    }
    assert_eq!(streamed.thinking, whole.thinking);
    assert!(a.ended() && b.ended());
    let items = a.items();
    assert_eq!(items, b.items());
    assert_eq!(items[0]["origin"], "p/m");
    assert_eq!(items[0]["items"][0], json!({"type": "thinking", "thinking": "hmm", "signature": "sig", "extra": 7}));
    assert_eq!(items[0]["items"][1]["data"], "enc");
}

#[test]
fn sa370_truncated_stream_has_no_items() {
    let events = streamed();
    let (mut stream, result) = run(&events[..events.len() - 2]);
    assert!(result.is_err() && !stream.is_complete() && stream.items().is_empty());
}

#[test]
fn sa370_block_index_limit() {
    let block = json!({"type": "text", "text": ""});
    let stop = json!({"type": "message_stop"});
    assert!(run(&[start(json!(1023), block.clone()), stop.clone()]).1.is_ok());
    for index in [json!(1024), json!(-1), Value::Null, json!("0")] {
        let (_, result) = run(&[start(index.clone(), block.clone()), stop.clone()]);
        assert!(result.unwrap_err().contains("索引"), "{index}");
    }
    let many = |n: usize| json!({"type": "message", "content": vec![block.clone(); n], "stop_reason": "end_turn"});
    assert!(run(&[many(1024)]).1.is_ok());
    assert!(run(&[many(1025)]).1.is_err());
}

#[test]
fn sa370_thinking_size_limit_and_errors_do_not_echo_the_response() {
    let block = json!({"type": "thinking", "thinking": "", "signature": "SECRETMARK"});
    let room = MAX_THINKING_BYTES - block.to_string().len();
    let fill = |extra: usize| {
        vec![
            start(json!(0), block.clone()),
            delta(0, json!({"type": "thinking_delta", "thinking": "x".repeat(room + extra)})),
            json!({"type": "message_stop"}),
        ]
    };
    assert!(run(&fill(0)).1.is_ok());
    let (mut stream, result) = run(&fill(1));
    let error = result.unwrap_err();
    assert!(error.contains("thinking") && !error.contains("SECRETMARK") && !error.contains("xxx"), "{error}");
    assert!(stream.items().is_empty() && stream.feed(&json!({"type": "message_stop"})).is_empty());
}

#[test]
fn sa370_unknown_fields_count_toward_the_thinking_limit() {
    let block = |pad: usize| json!({"type": "thinking", "thinking": "", "signature": "s", "extra": "x".repeat(pad)});
    let room = MAX_THINKING_BYTES - block(0).to_string().len();
    let (mut kept, result) = run(&[start(json!(0), block(room)), json!({"type": "message_stop"})]);
    assert!(result.is_ok());
    assert_eq!(kept.items()[0]["items"][0], block(room));
    let (mut over, result) = run(&[start(json!(0), block(room + 1)), json!({"type": "message_stop"})]);
    assert!(result.unwrap_err().contains("thinking") && over.items().is_empty());
}

#[test]
fn sa370_malformed_shapes_do_not_panic() {
    let bad_content = json!({"type": "message", "content": "SECRETMARK"});
    let error = run(&[bad_content]).1.unwrap_err();
    assert!(!error.contains("SECRETMARK"), "{error}");
    let (mut stream, result) = run(&[
        json!(5),
        json!({"type": "unknown_event"}),
        start(json!(0), json!({"type": "thinking", "thinking": 3})),
        delta(0, json!("not an object")),
        delta(0, json!({"type": "thinking_delta", "thinking": 9})),
        start(json!(1), json!({"type": "tool_use"})),
        delta(1, json!({"type": "input_json_delta", "partial_json": "{bad"})),
        json!({"type": "message_stop"}),
    ]);
    let calls = result.unwrap().tool_calls;
    assert_eq!((calls[0].id.as_str(), calls[0].name.as_str()), ("", ""));
    assert_eq!(calls[0].args["_raw_arguments"], "{bad");
    assert!(stream.items().is_empty());
    let server = json!({"type": "error", "error": {"type": "overloaded_error", "message": "busy"}});
    assert_eq!(AnthropicStream::new("p/m").feed(&server), [server]);
}
