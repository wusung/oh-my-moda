use super::*;
use oh_my_moda_config::settings::PluginRedirectsSettings;

fn test_plugin(name: &str, enabled: bool, options: serde_json::Value) -> InstalledPlugin {
    InstalledPlugin {
        hooks_notified: None,
        mcp_notified: None,
        name: name.to_string(),
        version: "1.0".to_string(),
        enabled,
        source: "default".to_string(),
        installed_at: "t".to_string(),
        options,
        redirected_to: None,
        path: None,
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
    // SA-273 Redo（驗收 #1b）：來源外掛保留該筆但停用，並記錄導向目標（move 語意）。
    let src = out.plugins.iter().find(|p| p.name == "legacy-plugin").expect("來源保留");
    assert!(!src.enabled);
    assert_eq!(src.redirected_to.as_deref(), Some("legacy-plugin@corp"));
    assert_eq!(out.plugins.iter().filter(|p| p.enabled).count(), 1);
}

#[test]
fn apply_plugin_redirects_is_idempotent_and_keeps_target_enabled() {
    // 重跑不得把副本改成停用（來源已停用＋已記錄 redirected_to 時略過）。
    let mut reg = PluginRegistry::default();
    reg.plugins.push(test_plugin("legacy-plugin", true, serde_json::json!({"a": 1})));
    let mut redirects = PluginRedirectsSettings::default();
    redirects.redirects.insert("legacy-plugin".to_string(), "legacy-plugin@corp".to_string());

    let once = apply_plugin_redirects(&reg, &redirects);
    let twice = apply_plugin_redirects(&once, &redirects);
    assert_eq!(once, twice);
    let dst = twice.plugins.iter().find(|p| p.name == "legacy-plugin@corp").unwrap();
    assert!(dst.enabled);
}

#[test]
fn apply_plugin_redirects_reenabled_source_is_moved_again() {
    // 使用者手動重新啟用來源後，下次套用再度導向：副本啟用、來源停用。
    let mut reg = PluginRegistry::default();
    reg.plugins.push(test_plugin("src", true, serde_json::json!({})));
    let mut redirects = PluginRedirectsSettings::default();
    redirects.redirects.insert("src".to_string(), "src@corp".to_string());
    let mut once = apply_plugin_redirects(&reg, &redirects);
    once.plugins.iter_mut().find(|p| p.name == "src@corp").unwrap().enabled = false;
    once.plugins.iter_mut().find(|p| p.name == "src").unwrap().enabled = true;

    let out = apply_plugin_redirects(&once, &redirects);
    assert!(!out.plugins.iter().find(|p| p.name == "src").unwrap().enabled);
    assert!(out.plugins.iter().find(|p| p.name == "src@corp").unwrap().enabled);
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
