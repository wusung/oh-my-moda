use super::super::Settings;
use super::*;

fn parse(json: &str) -> CheckpointSettings {
    serde_json::from_str::<Settings>(json).expect("settings parse").checkpoint
}

#[test]
fn default_matches_serde_default() {
    assert_eq!(CheckpointSettings::default().enabled, false);
    assert_eq!(CheckpointSettings::default().max_checkpoints, 100);
    assert_eq!(CheckpointSettings::default().cleanup_period_days, 30);
}

#[test]
fn missing_section_equals_empty_section() {
    // 整個 `checkpoint` 區段缺少 vs 區段為 `{}`
    // 兩者解析結果必須完全相同（D-157 驗收）。
    assert_eq!(parse("{}"), CheckpointSettings::default());
    assert_eq!(parse(r#"{"checkpoint": {}}"#), CheckpointSettings::default());
}
