use super::*;
use crate::settings::{layer_merge::overlay_managed, Settings};
use serde_json::json;

#[test]
fn bad_entry_is_dropped_and_reported() {
    let mut failures = Vec::new();
    let v = json!({"a": "off", "b": "name-only", "c": "bogus", "d": "user-invocable-only", "e": "on"});
    let o = parse_overrides(Some(&v), &mut failures);
    assert_eq!(o.len(), 4);
    assert_eq!(o["a"], SkillOverride::Off);
    assert_eq!(o["d"], SkillOverride::UserInvocableOnly);
    assert_eq!(failures.len(), 1);
    assert!(failures[0].starts_with("skillOverrides.c："), "{failures:?}");
}

#[test]
fn managed_overrides_win_per_skill() {
    let with = |pairs: &[(&str, SkillOverride)]| Settings {
        skill_overrides: pairs.iter().map(|(n, o)| (n.to_string(), *o)).collect(),
        ..Settings::default()
    };
    let file = with(&[("a", SkillOverride::On), ("b", SkillOverride::NameOnly)]);
    let merged = overlay_managed(&file, &with(&[("a", SkillOverride::Off)]));
    assert_eq!(merged.skill_overrides["a"], SkillOverride::Off);
    assert_eq!(merged.skill_overrides["b"], SkillOverride::NameOnly);
}

#[test]
fn default_auto_load_matches_serde_default() {
    assert_eq!(SkillsSettings::default().auto_load, true);
    assert_eq!(SkillsSettings::default().paths, Vec::<String>::new());
    // 整個 `skills` 區段缺少 vs 區段為 `{}`
    // 兩者解析結果必須完全相同（D-157 驗收）。
    let no_section: SkillsSettings =
        serde_json::from_str::<Settings>("{}").expect("parse").skills;
    let empty_section: SkillsSettings =
        serde_json::from_str::<Settings>(r#"{"skills": {}}"#).expect("parse").skills;
    assert_eq!(no_section, SkillsSettings::default());
    assert_eq!(empty_section, SkillsSettings::default());
}
