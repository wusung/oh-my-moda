use super::*;

fn thinking(t: &str, s: &str) -> ThinkingBlock {
    ThinkingBlock::Thinking { thinking: t.into(), signature: s.into() }
}

#[test]
fn budget_env_overrides_default_and_zero_disables() {
    assert_eq!(resolve_budget(None, None), None);
    assert_eq!(resolve_budget(Some("4096"), None), Some(4096));
    assert_eq!(resolve_budget(Some("4096"), Some(31_999)), Some(4096));
    assert_eq!(resolve_budget(Some("0"), Some(31_999)), None);
    assert_eq!(resolve_budget(Some("abc"), Some(31_999)), Some(31_999));
    assert_eq!(resolve_budget(Some(""), None), None);
}

#[test]
fn budget_is_clamped_below_max_tokens() {
    assert_eq!(clamp_budget(4096, 32_000), Some(4096));
    assert_eq!(clamp_budget(50_000, 32_000), Some(31_999));
    assert_eq!(clamp_budget(10, 32_000), Some(1024));
    assert_eq!(clamp_budget(4096, 1025), Some(1024));
    assert_eq!(clamp_budget(4096, 1024), None);
}

#[test]
fn request_param_only_when_budget_set() {
    let mut p = json!({"messages": [{"role": "user", "content": [{"type": "text", "text": "q"}]}]});
    apply_budget(&mut p, 32_000, None);
    assert!(p.get("thinking").is_none());
    apply_budget(&mut p, 32_000, Some(40_000));
    assert_eq!(p["thinking"], json!({"type": "enabled", "budget_tokens": 31_999}));
}

#[test]
fn tool_turn_without_leading_thinking_does_not_enable_thinking() {
    let user = json!({"role": "user", "content": [{"type": "text", "text": "q"}]});
    let bare = json!({"role": "assistant", "content": [{"type": "tool_use", "id": "t"}]});
    let signed = json!({"role": "assistant", "content": [{"type": "thinking"}, {"type": "tool_use", "id": "t"}]});
    let result = json!({"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t"}]});
    assert!(tool_turn_lacks_thinking(&[user.clone(), bare.clone(), result.clone()]));
    assert!(!tool_turn_lacks_thinking(&[user.clone(), signed.clone(), result.clone()]));
    // 同一回合後續的 tool_use 可以沒有 thinking。
    assert!(!tool_turn_lacks_thinking(&[user.clone(), signed, result.clone(), bare.clone(), result.clone()]));
    // 前一回合沒有 thinking 不影響新回合。
    assert!(!tool_turn_lacks_thinking(&[user.clone(), bare, result, user]));
}

#[test]
fn openai_reasoning_fields_are_parsed_without_signature() {
    assert_eq!(from_openai_message(&json!({"reasoning_content": "a", "reasoning": "b"})), vec![thinking("a", "")]);
    assert_eq!(from_openai_message(&json!({"reasoning_content": null, "reasoning": "b"})), vec![thinking("b", "")]);
    assert!(from_openai_message(&json!({"content": "x", "reasoning": {"k": 1}})).is_empty());
}

/// D-105 a20：工具續回合的 assistant 訊息若丟掉無簽章 thinking，續回合會被 guard 停用 thinking。
#[test]
fn unsigned_thinking_is_replayed_so_tool_continuation_keeps_thinking() {
    let mut assistant = Map::new();
    assistant.insert("role".into(), json!("assistant"));
    assistant.insert("content".into(), json!(""));
    attach(&mut assistant, &[thinking("plan", "")]);
    assistant.insert(
        "tool_calls".into(),
        json!([{"id": "t1", "type": "function", "function": {"name": "Read", "arguments": "{}"}}]),
    );
    let prompt = json!([
        {"role": "user", "content": "q"},
        Value::Object(assistant),
        {"role": "tool", "tool_call_id": "t1", "content": "out"},
    ])
    .to_string();
    let (_system, messages) = crate::anthropic::translate_prompt(&prompt);
    let mut payload = json!({"messages": messages});
    apply_budget(&mut payload, 32_000, Some(4_000));
    assert_eq!(payload["thinking"], json!({"type": "enabled", "budget_tokens": 4_000}));
}

#[test]
fn non_blank_thinking_and_redacted_blocks_are_replayed() {
    let mut msg = Map::new();
    attach(&mut msg, &[thinking("", "")]);
    assert!(msg.is_empty(), "blank blocks are never replayed");
    attach(&mut msg, &[thinking("unsigned", "")]);
    assert_eq!(
        replay_blocks(&Value::Object(msg.clone())),
        vec![json!({"type": "thinking", "thinking": "unsigned", "signature": ""})]
    );
    msg.clear();
    attach(&mut msg, &[thinking("t", "sig"), ThinkingBlock::Redacted { data: "enc".into() }]);
    assert_eq!(
        replay_blocks(&Value::Object(msg)),
        vec![
            json!({"type": "thinking", "thinking": "t", "signature": "sig"}),
            json!({"type": "redacted_thinking", "data": "enc"}),
        ]
    );
}
