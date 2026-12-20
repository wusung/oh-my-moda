use super::*;
use serde_json::json;

#[test]
fn legacy_rule_as_text_includes_label_description_tool_pattern() {
    let e = AutoModeEntry::Legacy(AutoModeRule {
        label: "bash:ls".into(),
        description: Some("唯讀 ls".into()),
        tool: "bash".into(),
        pattern: Some("ls *".into()),
    });
    assert_eq!(e.as_text(), "bash:ls: 唯讀 ls（tool=bash, pattern=ls *）");
    let bare = AutoModeEntry::Legacy(AutoModeRule { label: "fs".into(), tool: "read".into(), ..Default::default() });
    assert_eq!(bare.as_text(), "fs（tool=read）");
}

#[test]
fn entry_serializes_as_plain_string() {
    let legacy: AutoModeEntry = serde_json::from_value(json!({"label":"x","tool":"bash"})).unwrap();
    assert!(matches!(legacy, AutoModeEntry::Legacy(_)));
    assert_eq!(serde_json::to_value(&legacy).unwrap(), json!("x（tool=bash）"));
    let text: AutoModeEntry = serde_json::from_value(json!("Never push to main")).unwrap();
    assert_eq!(serde_json::to_value(&text).unwrap(), json!("Never push to main"));
}

#[test]
fn parse_section_rejects_non_object_and_non_array_category() {
    let mut f = Vec::new();
    assert_eq!(parse_section(Some(&json!("x")), &mut f), AutoModeSettings::default());
    assert_eq!(f, vec!["autoMode：必須是 JSON 物件，已略過".to_string()]);

    let mut f = Vec::new();
    let s = parse_section(Some(&json!({"allow":"oops","hard_deny":["No rm -rf"]})), &mut f);
    assert_eq!(s.allow, None);
    assert_eq!(s.hard_deny, Some(vec![AutoModeEntry::from("No rm -rf")]));
    assert_eq!(f, vec!["autoMode.allow：必須是字串陣列，已略過此分類".to_string()]);
}
