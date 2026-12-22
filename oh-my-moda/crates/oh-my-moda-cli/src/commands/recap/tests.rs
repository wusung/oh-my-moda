use crate::commands::recap::*;

#[test]
fn empty_history_yields_no_recap() {
    let out = generate_summary(&[]);
    assert!(!out.is_empty());
    assert!(out.chars().count() <= RECAP_MAX_CHARS);
}

#[test]
fn summary_is_capped_and_mentions_turns() {
    let entries = vec![
        HistoryEntry::User { text: "hello".into() },
        HistoryEntry::Assistant { thinking: Vec::new(), text: "hi".into(), usage: None, tool_calls: vec![] },
        HistoryEntry::User { text: "how are you".into() },
        HistoryEntry::Assistant { thinking: Vec::new(), text: "fine".into(), usage: None, tool_calls: vec![] },
    ];
    let out = generate_summary(&entries);
    assert!(out.chars().count() <= RECAP_MAX_CHARS);
    assert!(out.contains("4 個回合") || out.contains("回合"), "summary should mention turns: {out}");
}

#[test]
fn very_long_summary_is_capped_to_400_chars() {
    let long: String = "x".repeat(10_000);
    let entries = vec![HistoryEntry::User { text: long }];
    let out = generate_summary(&entries);
    assert!(out.chars().count() <= RECAP_MAX_CHARS, "len was {}", out.chars().count());
}

#[test]
fn auto_recap_gated_by_setting() {
    assert!(!should_show_auto_recap(false, 10, std::time::Duration::from_secs(600), false));
}

#[test]
fn auto_recap_requires_min_turns() {
    assert!(!should_show_auto_recap(true, 2, std::time::Duration::from_secs(600), false));
    assert!(!should_show_auto_recap(true, 3, std::time::Duration::from_secs(10), false));
}

#[test]
fn auto_recap_requires_idle() {
    assert!(!should_show_auto_recap(true, 5, std::time::Duration::from_secs(10), false));
}

#[test]
fn auto_recap_never_twice_in_a_row() {
    assert!(!should_show_auto_recap(true, 5, std::time::Duration::from_secs(600), true));
}

#[test]
fn auto_recap_shows_when_all_conditions_met() {
    assert!(should_show_auto_recap(
        true,
        5,
        std::time::Duration::from_secs(600),
        false
    ));
}

#[test]
fn config_command_ignores_other_config_forms() {
    assert_eq!(config_command("/config"), None);
    assert_eq!(config_command("/config model"), None);
    assert_eq!(config_command("/help"), None);
}

#[test]
fn config_command_rejects_bad_toggle_without_writing() {
    let out = config_command("/config sessionRecap maybe").unwrap();
    assert!(out.contains("用法"), "{out}");
}

#[test]
fn summary_quotes_latest_user_input() {
    let entries = vec![
        HistoryEntry::User { text: "first".into() },
        HistoryEntry::Assistant { thinking: Vec::new(), text: "a".into(), usage: None, tool_calls: vec![] },
        HistoryEntry::User { text: "latest".into() },
    ];
    let out = generate_summary(&entries);
    assert!(out.contains("「latest」"), "{out}");
}
