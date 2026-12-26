use super::super::Settings;
use super::*;

fn parse(json: &str) -> ContextSettings {
    serde_json::from_str::<Settings>(json).expect("settings parse").context
}

#[test]
fn default_matches_serde_default() {
    assert_eq!(ContextSettings::default().autocompact, "");
    assert_eq!(ContextSettings::default().auto_compact_window, None);
    assert_eq!(ContextSettings::default().summary_length, 30);
    assert_eq!(ContextSettings::default().preserve_remember, true);
}

#[test]
fn missing_section_equals_empty_section() {
    // 整個 `context` 區段缺少 vs 區段為 `{}`
    // 兩者解析結果必須完全相同（D-157 驗收）。
    assert_eq!(parse("{}"), ContextSettings::default());
    assert_eq!(parse(r#"{"context": {}}"#), ContextSettings::default());
}
