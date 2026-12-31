use super::*;
use crate::history::HistoryEntry;

#[test]
fn keep_latest_keeps_only_last_session_start() {
    let mut entries = vec![
        HistoryEntry::Injected { text: "hello".to_string() },
        HistoryEntry::Injected { text: "<system-reminder>\nSessionStart:first".to_string() },
        HistoryEntry::Injected { text: "world".to_string() },
        HistoryEntry::Injected { text: "<system-reminder>\nSessionStart:second".to_string() },
        HistoryEntry::Injected { text: "bye".to_string() },
    ];
    keep_latest(&mut entries);
    let texts: Vec<&str> = entries.iter().map(|e| match e {
        HistoryEntry::Injected { text } => text.as_str(),
        _ => "",
    }).collect();
    assert_eq!(texts, ["hello", "world", "<system-reminder>\nSessionStart:second", "bye"]);
}

#[test]
fn keep_latest_no_session_start_keeps_all() {
    let mut entries = vec![
        HistoryEntry::Injected { text: "a".to_string() },
        HistoryEntry::Injected { text: "b".to_string() },
    ];
    keep_latest(&mut entries);
    assert_eq!(entries.len(), 2);
}
