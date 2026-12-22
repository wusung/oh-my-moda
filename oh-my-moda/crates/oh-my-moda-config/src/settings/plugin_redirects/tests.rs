use crate::settings::Settings;
use super::PluginRedirectsSettings;

#[test]
fn plugin_redirects_parses_map_from_settings_section() {
    let settings: Settings = serde_json::from_str(
        r#"{"pluginRedirects": {"legacy-plugin": "legacy-plugin@corp-marketplace", "old": "new@mkt"}}"#,
    )
    .unwrap();
    assert_eq!(
        settings.plugin_redirects.redirect_for("legacy-plugin"),
        Some(&"legacy-plugin@corp-marketplace".to_string())
    );
    assert_eq!(
        settings.plugin_redirects.redirect_for("old"),
        Some(&"new@mkt".to_string())
    );
}

#[test]
fn plugin_redirects_default_empty_and_miss_returns_none() {
    let settings: Settings = serde_json::from_str("{}").unwrap();
    assert!(settings.plugin_redirects.redirects.is_empty());
    assert_eq!(settings.plugin_redirects.redirect_for("any-plugin"), None);
}

#[test]
fn plugin_redirects_only_affects_listed_plugins() {
    // NFR-267-01：受管理設定不得影響使用者個人設定中未受管理的外掛。
    let settings: Settings = serde_json::from_str(
        r#"{"pluginRedirects": {"a-plugin": "a-plugin@managed"}}"#,
    )
    .unwrap();
    assert_eq!(settings.plugin_redirects.redirect_for("unmanaged-plugin"), None);
    assert_eq!(settings.plugin_redirects.redirects.len(), 1);
}

fn layer(name: &str, json: &str) -> (String, std::path::PathBuf, Settings, crate::settings::FallbackParse) {
    let s: Settings = serde_json::from_str(json).unwrap();
    (name.to_string(), std::path::PathBuf::from(format!("{name}.json")), s, Default::default())
}

#[test]
fn plugin_redirects_ignored_when_only_user_layer_sets_it() {
    // FR-267-01（SA-273 Redo，驗收 #5）：pluginRedirects 只讀受管理層，使用者／專案層忽略。
    let file = layer("project", r#"{"pluginRedirects": {"a": "a@user-mkt"}}"#);
    let (merged, _, _) = crate::settings::merge_and_validate(None, Some(file));
    assert!(merged.plugin_redirects.redirects.is_empty());
}

#[test]
fn plugin_redirects_managed_layer_wins_and_user_layer_dropped() {
    let managed = layer("managed", r#"{"pluginRedirects": {"a": "a@corp"}}"#);
    let file = layer("project", r#"{"pluginRedirects": {"b": "b@user-mkt"}}"#);
    let (merged, _, _) = crate::settings::merge_and_validate(Some(managed), Some(file));
    assert_eq!(merged.plugin_redirects.redirect_for("a"), Some(&"a@corp".to_string()));
    assert_eq!(merged.plugin_redirects.redirect_for("b"), None);
}
