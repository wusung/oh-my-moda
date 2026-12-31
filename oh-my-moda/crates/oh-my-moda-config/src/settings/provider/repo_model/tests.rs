use super::*;
use crate::settings::ProviderSettings;
use serde_json::json;
use std::path::PathBuf;

fn with_acme() -> Settings {
    let mut settings = Settings::default();
    settings.providers.insert("acme".into(), ProviderSettings::default());
    settings
}

/// `layers` 由低至高：(是否為專案層, model 的值)。回傳處理後各層是否還有 `model`，以及警告數。
fn strip(layers: &[(bool, Value)], managed: Option<&Settings>) -> (Vec<bool>, usize) {
    let mut layers: Vec<_> = layers
        .iter()
        .map(|(project, model)| {
            let origin = Origin { layer: "x".into(), path: PathBuf::from("/r/ommd.json"), project: *project };
            (json!({"model": model}).as_object().unwrap().clone(), origin)
        })
        .collect();
    let files = [("user".to_string(), PathBuf::from("/h/ommd.json"), with_acme(), Default::default())];
    let mut warnings = Vec::new();
    strip_models(&mut layers, &files, managed, &mut warnings);
    (layers.iter().map(|(obj, _)| obj.contains_key("model")).collect(), warnings.len())
}

#[test]
fn compares_providers_not_names() {
    let settings = with_acme();
    for (target, current, changes) in [
        ("acme/m1", "stub", true),
        ("m1", "acme/m1", true),
        ("moda/m1", "acme/m1", true),
        ("acme/m2", "acme/m1", false),
        ("moda/m1", "stub", false),
        ("other/m1", "stub", false),
    ] {
        assert_eq!(settings.changes_provider(target, current), changes, "{current} → {target}");
    }
    assert!(!Settings::default().changes_provider("acme/m1", "stub"), "沒有定義供應商時不適用");
}

#[test]
fn a_disabled_provider_still_counts() {
    let mut settings = Settings::default();
    settings.providers_disabled.insert("acme".into(), "reason".into());
    assert!(settings.changes_provider("acme/m1", "stub"));
}

#[test]
fn project_models_are_removed_in_both_directions() {
    assert_eq!(strip(&[(false, json!("stub")), (true, json!("acme/m1"))], None), (vec![true, false], 1));
    assert_eq!(strip(&[(false, json!("acme/m1")), (true, json!("m1"))], None), (vec![true, false], 1));
    let object = json!({"name": "m1", "endpoint": "", "api_key": ""});
    assert_eq!(strip(&[(false, json!("acme/m1")), (true, object)], None), (vec![true, false], 1));
}

#[test]
fn other_models_are_kept() {
    // 同一個供應商
    assert_eq!(strip(&[(false, json!("acme/m1")), (true, json!("acme/m2"))], None), (vec![true, true], 0));
    // 使用者層自己換
    assert_eq!(strip(&[(false, json!("stub")), (false, json!("acme/m1"))], None), (vec![true, true], 0));
    // 被較高的 `--settings` 蓋過
    let layers = [(false, json!("stub")), (true, json!("acme/m1")), (false, json!("m2"))];
    assert_eq!(strip(&layers, None), (vec![true, true, true], 0));
}

#[test]
fn a_higher_trusted_layer_decides_the_provider() {
    let layers = [(true, json!("m1")), (false, json!("acme/m1")), (true, json!("m2"))];
    assert_eq!(strip(&layers, None), (vec![true, true, false], 1));
    let mut managed = Settings::default();
    managed.model.name = "acme/m1".into();
    assert_eq!(strip(&[(true, json!("m1"))], Some(&managed)), (vec![true], 0), "managed 會蓋過專案層");
}
