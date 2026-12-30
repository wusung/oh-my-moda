use super::ChatStream;
use crate::anthropic::sse::SseAccumulator;
use crate::error::TransportError;
use crate::error::fallback_status_of;
use crate::error::TransportKind;
use crate::traits::Generation;
use serde_json::{json, Value};

/// 一個串流片段（id 與 model 固定，避免手寫多層括號）。
fn chunk(delta: Value) -> Value {
    json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": delta}]})
}

/// 帶 `finish_reason` 的片段；`finish_reason` 在 `choices[0]`，與 `delta` 同層。
fn last(delta: Value, reason: &str) -> Value {
    let mut out = chunk(delta);
    out["choices"][0]["finish_reason"] = json!(reason);
    out
}

/// 只有一個工具片段的 `delta`。
fn tool(call: Value) -> Value {
    json!({"tool_calls": [call]})
}

fn run(fragments: &[Value]) -> (Vec<Value>, Result<Generation, anyhow::Error>) {
    let mut chat = ChatStream::default();
    let mut collected: Vec<Value> = Vec::new();
    let mut acc = SseAccumulator::default();
    for f in fragments {
        for ev in chat.feed(f) {
            collected.push(ev.clone());
            let line = format!("data: {}\n\n", ev);
            if let Err(e) = acc.feed_line(&line, &mut |_| {}) {
                return (collected, Err(e));
            }
        }
    }
    for ev in chat.finish() {
        collected.push(ev.clone());
        let line = format!("data: {}\n\n", ev);
        if let Err(e) = acc.feed_line(&line, &mut |_| {}) {
            return (collected, Err(e));
        }
    }
    (collected, acc.finish(0))
}

fn events_array(json_value: Value) -> Vec<Value> {
    serde_json::from_value::<Vec<Value>>(json_value).unwrap()
}

#[test]
fn b_three_content_fragments_one_start() {
    let (events, _) = run(&[
        chunk(json!({"content": "a"})),
        chunk(json!({"content": "b"})),
        last(json!({"content": "c"}), "stop"),
    ]);
    let starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start").collect();
    let deltas: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_delta").collect();
    assert_eq!(starts.len(), 1);
    assert_eq!(deltas.len(), 3);
    assert_eq!(deltas[0]["delta"]["text"], "a");
    assert_eq!(deltas[1]["delta"]["text"], "b");
    assert_eq!(deltas[2]["delta"]["text"], "c");
}

#[test]
fn b_three_reasoning_fragments_one_start() {
    let (events, generation) = run(&[
        chunk(json!({"reasoning_content": "r1"})),
        chunk(json!({"reasoning_content": "r2"})),
        last(json!({"reasoning_content": "r3"}), "stop"),
    ]);
    let starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start").collect();
    let deltas: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_delta").collect();
    assert_eq!(starts.len(), 1);
    assert_eq!(deltas.len(), 3);
    assert_eq!(starts[0]["content_block"]["type"], "thinking");
    assert_eq!(deltas[0]["delta"]["thinking"], "r1");
    assert_eq!(deltas[1]["delta"]["thinking"], "r2");
    assert_eq!(deltas[2]["delta"]["thinking"], "r3");
    let generation = generation.expect("應成功");
    let thinking_value = serde_json::to_value(&generation.thinking).unwrap();
    assert_eq!(
        thinking_value,
        json!([{"type": "thinking", "thinking": "r1r2r3", "signature": ""}])
    );
}

#[test]
fn b_text_thinking_text_three_blocks() {
    let (events, _) = run(&[
        chunk(json!({"content": "hello"})),
        chunk(json!({"reasoning_content": "think"})),
        last(json!({"content": "world"}), "stop"),
    ]);
    let starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start").collect();
    let stops: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_stop").collect();
    assert_eq!(starts.len(), 3);
    assert_eq!(starts[0]["index"], 0);
    assert_eq!(starts[0]["content_block"]["type"], "text");
    assert_eq!(starts[1]["index"], 1);
    assert_eq!(starts[1]["content_block"]["type"], "thinking");
    assert_eq!(starts[2]["index"], 2);
    assert_eq!(starts[2]["content_block"]["type"], "text");
    assert_eq!(stops.len(), 3);
    let types: Vec<&str> = events.iter().map(|e| e["type"].as_str().unwrap()).collect();
    assert_eq!(
        types,
        [
            "message_start",
            "content_block_start", "content_block_delta", "content_block_stop",
            "content_block_start", "content_block_delta", "content_block_stop",
            "content_block_start", "content_block_delta", "content_block_stop",
            "message_delta", "message_stop"
        ]
    );
}

#[test]
fn b_tool_no_id_uses_call_message_id_index() {
    // 訊息 id 為 cmpl-9，index 為 0，整個串流沒有工具 id
    let mut frag = last(tool(json!({"index": 0, "function": {"name": "Read", "arguments": "{\"p\":1}"}})), "stop");
    frag["id"] = json!("cmpl-9");
    let (events, _) = run(&[frag]);
    let tool_starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start" && e["content_block"]["type"] == "tool_use").collect();
    assert_eq!(tool_starts.len(), 1);
    assert_eq!(tool_starts[0]["content_block"]["id"], "call_cmpl-9_0");
}

#[test]
fn b_tool_id_no_index_then_no_id_no_index_one_tool() {
    // 第一片段有 id 沒有 index，後兩片段兩者都沒有；參數串接到同一工具
    let mut frag1 = last(tool(json!({"id": "call_x", "function": {"name": "A", "arguments": "hello"}})), "stop");
    frag1["id"] = json!("cmpl-e");
    let (events, generation) = run(&[
        frag1,
        chunk(tool(json!({"function": {"name": "A", "arguments": " world"}}))),
        last(tool(json!({"function": {"name": "A", "arguments": "!"}})), "stop"),
    ]);
    let tool_starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start" && e["content_block"]["type"] == "tool_use").collect();
    assert_eq!(tool_starts.len(), 1);
    assert_eq!(tool_starts[0]["content_block"]["id"], "call_x");
    let generation = generation.expect("應成功");
    assert_eq!(generation.tool_calls.len(), 1);
    assert_eq!(generation.tool_calls[0].args, json!({"_raw_arguments": "hello world!"}));
}

#[test]
fn b_tool_index_and_no_index_mixed_two_tools() {
    // 有 index 與沒有 index 的工具混合，兩個工具，參數不混在一起
    // 先只用一個 fragment 確認兩個工具都能正確建立
    let mut frag1 = last(json!({"tool_calls": [
        {"index": 0, "id": "call_i", "function": {"name": "I", "arguments": "aaa"}},
        {"id": "call_n", "function": {"name": "N", "arguments": "bbb"}}
    ]}), "stop");
    frag1["id"] = json!("cmpl-f");
    let (events, generation) = run(&[frag1]);
    let tool_starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start" && e["content_block"]["type"] == "tool_use").collect();
    assert_eq!(tool_starts.len(), 2);
    assert_eq!(tool_starts[0]["content_block"]["id"], "call_i");
    assert_eq!(tool_starts[1]["content_block"]["id"], "call_n");
    let generation = generation.expect("應成功");
    assert_eq!(generation.tool_calls.len(), 2);
    assert_eq!(generation.tool_calls[0].args, json!({"_raw_arguments": "aaa"}));
    assert_eq!(generation.tool_calls[1].args, json!({"_raw_arguments": "bbb"}));
}

#[test]
fn b_message_source_two_tools_delta_source_one_tool() {
    // 來源是 message：兩個 tool_calls 都沒有 id 與 index → 兩個工具
    // finish_reason 在 choices[0]，與 message 同層
    let mut frag = json!({"id": "cmpl-g", "model": "m1", "choices": [{"index": 0, "message": {"role": "assistant", "tool_calls": []}}]});
    frag["choices"][0]["finish_reason"] = json!("stop");
    frag["choices"][0]["message"]["tool_calls"] = json!([
        {"function": {"name": "A", "arguments": "{}"}},
        {"function": {"name": "B", "arguments": "{}"}}
    ]);
    let (events, _) = run(&[frag]);
    let tool_starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start" && e["content_block"]["type"] == "tool_use").collect();
    assert_eq!(tool_starts.len(), 2);

    // 對照：同樣內容放在 delta 時是一個工具
    let mut frag2 = last(json!({"tool_calls": [
        {"function": {"name": "A", "arguments": "{}"}},
        {"function": {"name": "B", "arguments": "{}"}}
    ]}), "stop");
    frag2["id"] = json!("cmpl-g2");
    let (events2, _) = run(&[frag2]);
    let tool_starts2: Vec<_> = events2.iter().filter(|e| e["type"] == "content_block_start" && e["content_block"]["type"] == "tool_use").collect();
    assert_eq!(tool_starts2.len(), 1);
}

#[test]
fn b_first_delta_role_and_tool_then_continuation_one_tool() {
    // role 與 tool_calls 同層放在 delta（不是放在工具裡），兩段參數接成 {"a": 1} → 一個工具
    let (events, generation) = run(&[
        chunk(json!({"role": "assistant", "tool_calls": [{"index": 0, "id": "call_h", "function": {"name": "H", "arguments": "{\"a\":"}}]})),
        last(json!({"tool_calls": [{"index": 0, "function": {"name": "H", "arguments": "1}"}}]}), "stop"),
    ]);
    let tool_starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start" && e["content_block"]["type"] == "tool_use").collect();
    assert_eq!(tool_starts.len(), 1);
    assert_eq!(tool_starts[0]["content_block"]["id"], "call_h");
    let generation = generation.expect("應成功");
    assert_eq!(generation.tool_calls.len(), 1);
    assert_eq!(generation.tool_calls[0].id, "call_h");
    assert_eq!(generation.tool_calls[0].args, json!({"a": 1}));
}

#[test]
fn b_error_code_529_and_502_with_invalid_type() {
    let (events, _) = run(&[json!({"error": {"message": "overloaded", "code": 529}})]);
    assert_eq!(events[0]["error"]["type"], "overloaded_error");

    let (events, _) = run(&[json!({"error": {"message": "boom", "code": 502, "type": "invalid_request_error"}})]);
    assert_eq!(events[0]["error"]["type"], "api_error");
}

#[tokio::test]
async fn t18_thinking_text_two_tools_full_array() {
    let mut last_frag = last(tool(json!({"index": 1, "id": "call_2", "function": {"name": "Write", "arguments": "{}"}})), "tool_calls");
    last_frag["usage"] = json!({"prompt_tokens": 100, "completion_tokens": 10, "prompt_tokens_details": {"cached_tokens": 40}});
    let (events, generation) = run(&[
        chunk(json!({"reasoning_content": "thinking"})),
        chunk(json!({"content": "hello"})),
        chunk(tool(json!({"index": 0, "id": "call_1", "function": {"name": "Read", "arguments": "{\"p\":1}"}}))),
        last_frag,
    ]);
    let expected = events_array(json!([
        {"type": "message_start", "message": {"id": "cmpl-1", "type": "message", "role": "assistant", "model": "m1", "content": []}},
        {"type": "content_block_start", "index": 0, "content_block": {"type": "thinking", "thinking": "", "signature": ""}},
        {"type": "content_block_delta", "index": 0, "delta": {"type": "thinking_delta", "thinking": "thinking"}},
        {"type": "content_block_stop", "index": 0},
        {"type": "content_block_start", "index": 1, "content_block": {"type": "text", "text": ""}},
        {"type": "content_block_delta", "index": 1, "delta": {"type": "text_delta", "text": "hello"}},
        {"type": "content_block_stop", "index": 1},
        {"type": "content_block_start", "index": 2, "content_block": {"type": "tool_use", "id": "call_1", "name": "Read", "input": {}}},
        {"type": "content_block_delta", "index": 2, "delta": {"type": "input_json_delta", "partial_json": "{\"p\":1}"}},
        {"type": "content_block_stop", "index": 2},
        {"type": "content_block_start", "index": 3, "content_block": {"type": "tool_use", "id": "call_2", "name": "Write", "input": {}}},
        {"type": "content_block_delta", "index": 3, "delta": {"type": "input_json_delta", "partial_json": "{}"}},
        {"type": "content_block_stop", "index": 3},
        {"type": "message_delta", "delta": {"stop_reason": "tool_use"}, "usage": {"input_tokens": 60, "cache_read_input_tokens": 40, "output_tokens": 10}},
        {"type": "message_stop"}
    ]));
    assert_eq!(events, expected, "events: {events:#?}");
    let generation = generation.expect("有 finish_reason 應成功");
    assert_eq!(generation.text, "hello");
    assert_eq!(generation.tool_calls.len(), 2);
    assert_eq!(generation.tool_calls[0].id, "call_1");
    assert_eq!(generation.tool_calls[0].name, "Read");
    assert_eq!(generation.tool_calls[0].args, json!({"p": 1}));
    assert_eq!(generation.tool_calls[1].id, "call_2");
    assert_eq!(generation.tool_calls[1].name, "Write");
    assert_eq!(generation.tool_calls[1].args, json!({}));
    let u = generation.usage.expect("有 usage");
    assert_eq!(u.input_tokens, 60);
    assert_eq!(u.cache_read_input_tokens, 40);
    assert_eq!(u.output_tokens, 10);
    assert!(u.has_tokens());
}

#[tokio::test]
async fn t1_two_tools_interleaved_params() {
    // 兩個工具的參數交錯送達，但各自拼接不混在一起
    let (events, generation) = run(&[
        chunk(tool(json!({"index": 0, "id": "call_a", "function": {"name": "A", "arguments": "aaa"}}))),
        chunk(tool(json!({"index": 1, "id": "call_b", "function": {"name": "B", "arguments": "bbb"}}))),
        chunk(tool(json!({"index": 0, "id": "call_a", "function": {"name": "A", "arguments": "111"}}))),
        last(tool(json!({"index": 1, "id": "call_b", "function": {"name": "B", "arguments": "222"}})), "stop"),
    ]);
    let stop_reason = events.iter().find(|e| e["type"] == "message_delta").and_then(|e| e["delta"]["stop_reason"].as_str()).unwrap();
    assert_eq!(stop_reason, "tool_use");
    let generation = generation.expect("應成功");
    assert_eq!(generation.tool_calls.len(), 2);
    assert_eq!(generation.tool_calls[0].args, json!({"_raw_arguments": "aaa111"}));
    assert_eq!(generation.tool_calls[1].args, json!({"_raw_arguments": "bbb222"}));
}

#[tokio::test]
async fn t2_empty_arguments_becomes_empty_object() {
    let (_events, generation) = run(&[last(tool(json!({"index": 0, "id": "call_a", "function": {"name": "A", "arguments": ""}})), "stop")]);
    let generation = generation.expect("應成功");
    assert_eq!(generation.tool_calls.len(), 1);
    assert_eq!(generation.tool_calls[0].args, json!({}));
}

#[tokio::test]
async fn t3_usage_after_finish_reason() {
    let mut frag2 = chunk(json!({}));
    frag2["usage"] = json!({"prompt_tokens": 100, "completion_tokens": 2, "prompt_tokens_details": {"cached_tokens": 40}});
    let (_, generation) = run(&[last(json!({"content": "hi"}), "stop"), frag2]);
    let generation = generation.expect("應成功");
    assert_eq!(generation.text, "hi");
    let u = generation.usage.expect("usage 應出現在最後");
    assert_eq!(u.input_tokens, 60);
    assert_eq!(u.cache_read_input_tokens, 40);
    assert_eq!(u.output_tokens, 2);
    assert!(u.has_tokens());
}

#[tokio::test]
async fn t4_no_usage_has_tokens_false() {
    let (_, generation) = run(&[last(json!({"content": "hi"}), "stop")]);
    let generation = generation.expect("應成功");
    assert_eq!(generation.text, "hi");
    assert!(generation.usage.is_none() || !generation.usage.as_ref().unwrap().has_tokens());
}

#[tokio::test]
async fn t5_no_finish_reason_is_error() {
    let (_, generation) = run(&[chunk(json!({"content": "hi"}))]);
    let err = generation.expect_err("沒 finish_reason 應錯誤");
    let te = err.downcast_ref::<TransportError>().expect("應為 TransportError");
    assert!(matches!(te.kind, TransportKind::Connection));

    let (_, generation) = run(&[last(json!({"content": "hi"}), "stop")]);
    let generation = generation.expect("有 finish_reason 應成功");
    assert_eq!(generation.text, "hi");
}

#[tokio::test]
async fn t6_stream_error_maps_type() {
    let (events, generation) = run(&[json!({"error": {"message": "boom", "type": "server_error"}})]);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["type"], "error");
    assert_eq!(events[0]["error"]["type"], "api_error");
    assert_eq!(events[0]["error"]["message"], "boom");
    let err = generation.expect_err("error 事件應回傳 Err");
    assert!(err.to_string().contains("boom"), "錯誤訊息應含 boom: {err}");
    assert_eq!(fallback_status_of(&err), Some(500));

    let (events, generation) = run(&[json!({"error": {"message": "bad request", "type": "invalid_request_error", "code": 400}})]);
    assert_eq!(events[0]["error"]["type"], "invalid_request_error");
    let err = generation.expect_err("invalid_request 應回傳 Err");
    assert_eq!(fallback_status_of(&err), None);
}

#[test]
fn t8_stop_reason_mapping() {
    for (fr, expected) in [
        ("length", "max_tokens"),
        ("content_filter", "refusal"),
        ("unknown_value", "other"),
    ] {
        let mut chat = ChatStream::default();
        chat.feed(&last(json!({"content": "hi"}), fr));
        let events = chat.finish();
        let sr = events.iter().find(|e| e["type"] == "message_delta").and_then(|e| e["delta"]["stop_reason"].as_str()).unwrap();
        assert_eq!(sr, expected, "finish_reason {fr}");
    }
}

#[test]
fn is_complete_before_and_after_finish_reason() {
    let mut chat = ChatStream::default();
    assert!(!chat.is_complete());
    chat.feed(&last(json!({"content": "hi"}), "stop"));
    assert!(chat.is_complete());
}

#[test]
fn finish_second_call_returns_empty() {
    let mut chat = ChatStream::default();
    chat.feed(&last(json!({"content": "hi"}), "stop"));
    let first = chat.finish();
    assert!(!first.is_empty());
    let second = chat.finish();
    assert!(second.is_empty());
}

#[test]
fn b_error_null_every_chunk_still_completes() {
    // 每個片段最上層都帶 "error": null 不應被當成錯誤，串流應正常完成
    let (events, generation) = run(&[
        json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": {"content": "a"}}], "error": serde_json::Value::Null}),
        json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": {"content": "b"}}], "error": serde_json::Value::Null}),
        last(json!({"content": "c"}), "stop"),
    ]);
    let starts: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_start").collect();
    let deltas: Vec<_> = events.iter().filter(|e| e["type"] == "content_block_delta").collect();
    assert_eq!(starts.len(), 1);
    assert_eq!(deltas.len(), 3);
    assert_eq!(deltas[0]["delta"]["text"], "a");
    assert_eq!(deltas[1]["delta"]["text"], "b");
    assert_eq!(deltas[2]["delta"]["text"], "c");
    let generation = generation.expect("error: null 不應視為錯誤，應完成");
    assert_eq!(generation.text, "abc");
}

#[tokio::test]
async fn t_delta_null_with_message() {
    // "delta": null 且同時有 message：回退到 message，取得文字（delta 與 message 在 choices[0] 同層，不用 last 包裝）
    let (_, generation) = run(&[json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": serde_json::Value::Null, "message": {"role": "assistant", "content": "hello"}, "finish_reason": "stop"}]})]);
    let generation = generation.expect("delta 為 null 時應回退到 message 的內容");
    assert_eq!(generation.text, "hello");
}

#[tokio::test]
async fn t_usage_null_then_value() {
    // 前面的片段最上層帶 "usage": null、最後一個帶用量：用量以最後一個非 null 為準
    let mut frag = last(json!({"content": "hi"}), "stop");
    frag["usage"] = json!({"prompt_tokens": 100, "completion_tokens": 2, "prompt_tokens_details": {"cached_tokens": 40}});
    let (_, generation) = run(&[
        json!({"id": "cmpl-1", "model": "m1", "choices": [{"index": 0, "delta": {"content": "a"}}], "usage": serde_json::Value::Null}),
        frag,
    ]);
    let generation = generation.expect("應成功");
    let u = generation.usage.expect("usage 應以最後一個非 null 為準");
    assert_eq!(u.input_tokens, 60);
    assert_eq!(u.cache_read_input_tokens, 40);
    assert_eq!(u.output_tokens, 2);
    assert!(u.has_tokens());
}
