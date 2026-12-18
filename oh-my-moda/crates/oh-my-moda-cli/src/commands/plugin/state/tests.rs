use super::*;
use oh_my_moda_config::settings::PluginRedirectsSettings;

fn test_plugin(name: &str, enabled: bool, options: serde_json::Value) -> InstalledPlugin {
    InstalledPlugin {
        name: name.to_string(),
        version: "1.0".to_string(),
        enabled,
        source: "default".to_string(),
        installed_at: "t".to_string(),
        options,
    }
}

#[test]
fn apply_plugin_redirects_inherits_enabled_and_options() {
    // FR-267-02／FR-267-03：導向後受管理副本保留來源外掛的啟用狀態與非機密選項。
    let mut reg = PluginRegistry::default();
    reg.plugins.push(test_plugin(
        "legacy-plugin",
        true,
        serde_json::json!({"theme": "dark", "timeout": 30}),
    ));
    let mut redirects = PluginRedirectsSettings::default();
    redirects
        .redirects
        .insert("legacy-plugin".to_string(), "legacy-plugin@corp".to_string());

    let out = apply_plugin_redirects(&reg, &redirects);
    let target = out
        .plugins
        .iter()
        .find(|p| p.name == "legacy-plugin@corp")
        .expect("受管理副本應出現在註冊");
    assert_eq!(target.enabled, true);
    assert_eq!(
        target.options,
        serde_json::json!({"theme": "dark", "timeout": 30})
    );
    // 來源外掛保留（未被移除或停用）
    assert!(out.plugins.iter().any(|p| p.name == "legacy-plugin"));
    assert_eq!(
        out.plugins.iter().find(|p| p.name == "legacy-plugin").unwrap().enabled,
        true
    );
}

#[test]
fn apply_plugin_redirects_only_affects_listed_plugins() {
    // NFR-267-01：未列入 pluginRedirects 的外掛不受影響。
    let mut reg = PluginRegistry::default();
    reg.plugins.push(test_plugin("untouched-plugin", false, serde_json::json!({})));
    let mut redirects = PluginRedirectsSettings::default();
    redirects
        .redirects
        .insert("other-plugin".to_string(), "other-plugin@corp".to_string());

    let out = apply_plugin_redirects(&reg, &redirects);
    assert_eq!(out.plugins.len(), 1);
    assert_eq!(out.plugins[0].name, "untouched-plugin");
    assert_eq!(out.plugins[0].enabled, false);
}

#[test]
fn apply_plugin_redirects_existing_target_inherits_from_source() {
    // 目標若已存在，以來源外掛的啟用狀態與選項覆蓋。
    let mut reg = PluginRegistry::default();
    reg.plugins.push(test_plugin("src-plugin", true, serde_json::json!({"k": "v"})));
    reg.plugins.push(test_plugin("dst-plugin", false, serde_json::json!({"old": true})));
    let mut redirects = PluginRedirectsSettings::default();
    redirects.redirects.insert("src-plugin".to_string(), "dst-plugin".to_string());

    let out = apply_plugin_redirects(&reg, &redirects);
    let dst = out
        .plugins
        .iter()
        .find(|p| p.name == "dst-plugin")
        .expect("dst 外掛存在");
    assert_eq!(dst.enabled, true);
    assert_eq!(dst.options, serde_json::json!({"k": "v"}));
}
