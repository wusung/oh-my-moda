use super::*;
use crate::history::{HistoryEntry, TRUNCATION_MARKER_PREFIX};

#[test]
fn mark_strip_roundtrip() {
    let text = "hello assistant";
    let marked = mark(text);
    assert_eq!(strip(&marked).unwrap(), text);
}

#[test]
fn strip_plain_text_is_none() {
    assert_eq!(strip("plain user text"), None);
    assert_eq!(strip(""), None);
}

#[test]
fn plain_role_assistant_prefix() {
    let marked = mark("hi");
    let (role, content) = plain_role(&marked, false);
    assert_eq!(role, "assistant");
    assert_eq!(content, "hi");
}

#[test]
fn plain_role_truncation_marker() {
    let marked = format!("{}earlier omitted", TRUNCATION_MARKER_PREFIX);
    let (role, content) = plain_role(&marked, false);
    assert_eq!(role, "system");
    assert_eq!(content, "earlier omitted");
}

#[test]
fn plain_role_first_with_system() {
    let (role, content) = plain_role("first user text", true);
    assert_eq!(role, "system");
    assert_eq!(content, "first user text");
}

#[test]
fn plain_role_plain_user() {
    let (role, content) = plain_role("plain user text", false);
    assert_eq!(role, "user");
    assert_eq!(content, "plain user text");
}

#[test]
fn to_generation_assistant_text_marked() {
    let entry = HistoryEntry::Assistant {
        thinking: Vec::new(), text: "hi".to_string(),
        usage: None,
        tool_calls: vec![],
    };
    let generated = entry.to_generation();
    let stripped = strip(&generated.text);
    assert_eq!(stripped, Some("hi"));
}

#[test]
fn to_generation_user_text_unmarked() {
    let entry = HistoryEntry::User {
        text: "hi".to_string(),
    };
    let generated = entry.to_generation();
    assert_eq!(strip(&generated.text), None);
}
