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
