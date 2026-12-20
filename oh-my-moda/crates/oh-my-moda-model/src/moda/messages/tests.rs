use super::*;

#[test]
fn message_array_is_expanded_with_roles() {
    let prompt = r#"[{"role":"user","content":"q1"},{"role":"assistant","content":"a1"},{"role":"user","content":"q2"}]"#;
    let roles: Vec<String> =
        prompt_messages(prompt).iter().map(|m| m["role"].as_str().unwrap().to_string()).collect();
    assert_eq!(roles, ["user", "assistant", "user"]);
}

#[test]
fn tool_message_keeps_id_and_drops_is_error() {
    let prompt = r#"[{"role":"tool","content":"x","tool_call_id":"c1","is_error":true}]"#;
    let msgs = prompt_messages(prompt);
    assert_eq!(msgs[0]["tool_call_id"], "c1");
    assert!(msgs[0].get("is_error").is_none());
}

#[test]
fn plain_text_prompt_stays_single_user_message() {
    for prompt in ["hi", "[1,2]", "[]", r#"{"role":"user"}"#] {
        assert_eq!(prompt_messages(prompt), vec![json!({"role": "user", "content": prompt})]);
    }
}
