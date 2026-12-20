use super::*;
use crate::history::HistoryEntry;

#[test]
fn plain_assistant_entry_maps_to_assistant_role() {
    let g = HistoryEntry::Assistant { text: "a1".into(), tool_calls: Vec::new() }.to_generation();
    assert!(g.tool_calls.is_empty());
    assert_eq!(plain_role(&g.text, false), ("assistant", "a1".to_string()));
}

#[test]
fn user_entry_stays_user() {
    let g = HistoryEntry::User { text: "q1".into() }.to_generation();
    assert_eq!(plain_role(&g.text, false), ("user", "q1".to_string()));
}

#[test]
fn truncation_marker_is_system_and_system_slot_is_system() {
    let marker = format!("{TRUNCATION_MARKER_PREFIX}cut");
    assert_eq!(plain_role(&marker, false), ("system", "cut".to_string()));
    assert_eq!(plain_role("sys", true), ("system", "sys".to_string()));
}
