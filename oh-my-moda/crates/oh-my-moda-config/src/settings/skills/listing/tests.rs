use super::*;
use crate::settings::{layer_merge::overlay_managed, Settings};
use serde_json::json;

fn parse(value: Value) -> (SkillListingSettings, Vec<String>) {
    let mut failures = Vec::new();
    let settings = SkillListingSettings::parse(value.as_object().unwrap(), &mut failures);
    (settings, failures)
}

#[test]
fn defaults_and_budget_conversion() {
    let (s, failures) = parse(json!({}));
    assert!(failures.is_empty());
    assert_eq!(s.max_desc_chars(), 1536);
    assert_eq!(s.budget_chars(Some(200_000)), 8000);
    assert_eq!(s.budget_chars(Some(1_000_000)), 40_000);
    assert_eq!(s.budget_chars(None), 8000);
    let (s, _) = parse(json!({"skillListingMaxDescChars": 100, "skillListingBudgetFraction": 1}));
    assert_eq!((s.max_desc_chars(), s.budget_chars(Some(1000))), (100, 4000));
}

#[test]
fn invalid_values_are_reported_and_ignored() {
    for bad in [json!(0), json!(-1), json!(1.5), json!("100"), json!(null)] {
        let (s, failures) = parse(json!({"skillListingMaxDescChars": bad}));
        assert_eq!(s, SkillListingSettings::default());
        assert!(failures[0].starts_with("skillListingMaxDescChars："), "{failures:?}");
    }
    for bad in [json!(0), json!(-0.1), json!(1.01), json!("0.5")] {
        let (s, failures) = parse(json!({"skillListingBudgetFraction": bad}));
        assert_eq!(s, SkillListingSettings::default());
        assert!(failures[0].starts_with("skillListingBudgetFraction："), "{failures:?}");
    }
    assert_eq!(["5000", " 7 ", "0", "-1", "abc"].map(parse_budget), [Some(5000), Some(7), None, None, None]);
}

#[test]
fn managed_wins_per_key() {
    let with = |v: Value| Settings { skill_listing: parse(v).0, ..Settings::default() };
    let file = with(json!({"skillListingMaxDescChars": 100, "skillListingBudgetFraction": 0.5}));
    let merged = overlay_managed(&file, &with(json!({"skillListingMaxDescChars": 200})));
    assert_eq!(merged.skill_listing.max_desc_chars(), 200);
    assert_eq!(merged.skill_listing.budget_chars(Some(1000)), 2000);
}
