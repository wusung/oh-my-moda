use super::super::Settings;
use super::*;

fn parse(json: &str) -> PermissionsSettings {
    serde_json::from_str::<Settings>(json).expect("settings parse").permissions
}

#[test]
fn default_matches_serde_default() {
    assert_eq!(PermissionsSettings::default().plans_directory, "~/.moda/plans");
}

#[test]
fn missing_section_equals_empty_section() {
    // 整個 `permissions` 區段缺少 vs 區段為 `{}`
    // 兩者解析結果必須完全相同（D-157 驗收）。
    assert_eq!(parse("{}"), PermissionsSettings::default());
    assert_eq!(parse(r#"{"permissions": {}}"#), PermissionsSettings::default());
}
