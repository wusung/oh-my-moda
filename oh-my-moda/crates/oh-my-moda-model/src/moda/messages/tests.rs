use super::*;

#[test]
fn plain_text_becomes_single_user() {
    let msgs = prompt_messages("hello");
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0]["role"], "user");
    assert_eq!(msgs[0]["content"], "hello");
}

#[test]
fn array_keeps_roles_in_order() {
    let prompt = serde_json::to_string(&json!([
        {"role": "user", "content": "q"},
        {"role": "assistant", "content": "a"},
        {"role": "user", "content": "q2"}
    ])).unwrap();
    let msgs = prompt_messages(&prompt);
    assert_eq!(msgs.len(), 3);
    assert_eq!(msgs[0]["role"], "user");
    assert_eq!(msgs[0]["content"], "q");
    assert_eq!(msgs[1]["role"], "assistant");
    assert_eq!(msgs[1]["content"], "a");
    assert_eq!(msgs[2]["role"], "user");
    assert_eq!(msgs[2]["content"], "q2");
}

#[test]
fn tool_message_strips_is_error_keeps_tool_call_id() {
    let prompt = serde_json::to_string(&json!([
        {"role": "user", "content": "edit x"},
        {"role": "assistant", "content": "", "tool_calls": [{"id": "call_1", "type": "function", "function": {"name": "edit", "arguments": "{}"}}]},
        {"role": "tool", "tool_call_id": "call_1", "content": "ok", "is_error": true},
        {"role": "assistant", "content": "done"},
        {"role": "user", "content": "q2"}
    ])).unwrap();
    let msgs = prompt_messages(&prompt);
    assert_eq!(msgs.len(), 5);
    assert_eq!(msgs[0]["role"], "user");
    assert_eq!(msgs[1]["role"], "assistant");
    assert_eq!(msgs[1]["tool_calls"][0]["id"], "call_1");
    assert_eq!(msgs[2]["role"], "tool");
    assert_eq!(msgs[2]["tool_call_id"], "call_1");
    assert_eq!(msgs[2].get("is_error"), None);
    assert_eq!(msgs[3]["role"], "assistant");
    assert_eq!(msgs[3]["content"], "done");
    assert_eq!(msgs[4]["role"], "user");
}

#[test]
fn empty_array_becomes_single_user_with_content() {
    let msgs = prompt_messages("[]");
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0]["role"], "user");
    assert_eq!(msgs[0]["content"], "[]");
}

#[test]
fn non_array_json_object_becomes_single_user() {
    let msgs = prompt_messages("{\"a\":1}");
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0]["role"], "user");
    assert_eq!(msgs[0]["content"], "{\"a\":1}");
}

/// D-089：thinking 只供 anthropic 回送，moda 端點不應收到內部欄位。
#[test]
fn assistant_thinking_blocks_are_not_sent() {
    let prompt = json!([
        {"role": "assistant", "content": "a", "thinking_blocks": [{"type": "thinking", "thinking": "t", "signature": "s"}]}
    ])
    .to_string();
    assert_eq!(prompt_messages(&prompt), vec![json!({"role": "assistant", "content": "a"})]);
}

/// D-198：同一回合的多則使用者訊息是一則 user 訊息的獨立區塊；單則維持字串。
#[test]
fn adjacent_user_messages_become_separate_blocks() {
    let prompt = json!([
        {"role": "user", "content": "q"},
        {"role": "assistant", "content": "a"},
        {"role": "user", "content": "m1"},
        {"role": "user", "content": "m2"},
        {"role": "user", "content": "m3"}
    ])
    .to_string();
    let block = |t: &str| json!({"type": "text", "text": t});
    assert_eq!(prompt_messages(&prompt), vec![
        json!({"role": "user", "content": "q"}),
        json!({"role": "assistant", "content": "a"}),
        json!({"role": "user", "content": [block("m1"), block("m2"), block("m3")]}),
    ]);
}
