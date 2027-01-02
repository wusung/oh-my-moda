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

/// 已安裝、目錄存在的目標（測試的 `is_dir` 一律回 true，除非另行指定）。
fn installed(name: &str) -> InstalledPlugin {
    InstalledPlugin { path: Some(format!("/plugins/{name}")), ..test_plugin(name, true, serde_json::json!({})) }
}

fn apply(reg: &PluginRegistry, redirects: &PluginRedirectsSettings) -> PluginRegistry {
    apply_plugin_redirects(reg, redirects, &|_| true).0
}

#[test]
fn apply_plugin_redirects_skips_targets_that_cannot_load() {
    let pathless = InstalledPlugin { path: None, ..installed("dst") };
    for (target, dir_exists) in [(None, true), (Some(pathless), true), (Some(installed("dst")), false)] {
        let mut reg = PluginRegistry::default();
        reg.plugins.push(test_plugin("src", true, serde_json::json!({})));
        reg.plugins.extend(target);
        let mut redirects = PluginRedirectsSettings::default();
        redirects.redirects.insert("src".to_string(), "dst".to_string());

        let (out, warnings) = apply_plugin_redirects(&reg, &redirects, &|_| dir_exists);
        assert_eq!(out, reg, "紀錄不得改動");
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains("src") && warnings[0].contains("dst"), "{warnings:?}");
        assert!(!warnings[0].contains("plugin enable"), "原外掛未停用：{warnings:?}");
    }
}

#[test]
fn apply_plugin_redirects_tells_how_to_restore_a_disabled_source() {
    let mut reg = PluginRegistry::default();
    let moved = InstalledPlugin { redirected_to: Some("dst".to_string()), ..test_plugin("src", false, serde_json::json!({})) };
    reg.plugins.push(moved);
    let mut redirects = PluginRedirectsSettings::default();
    redirects.redirects.insert("src".to_string(), "dst".to_string());

    let (out, warnings) = apply_plugin_redirects(&reg, &redirects, &|_| true);
    assert_eq!(out, reg, "不自動啟用");
    assert!(warnings[0].contains("ommd plugin enable src"), "{warnings:?}");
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
    reg.plugins.push(installed("legacy-plugin@corp"));
    let mut redirects = PluginRedirectsSettings::default();
    redirects
        .redirects
        .insert("legacy-plugin".to_string(), "legacy-plugin@corp".to_string());

    let out = apply(&reg, &redirects);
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
    reg.plugins.push(installed("legacy-plugin@corp"));
    let mut redirects = PluginRedirectsSettings::default();
    redirects.redirects.insert("legacy-plugin".to_string(), "legacy-plugin@corp".to_string());

    let once = apply(&reg, &redirects);
    let twice = apply(&once, &redirects);
    assert_eq!(once, twice);
    let dst = twice.plugins.iter().find(|p| p.name == "legacy-plugin@corp").unwrap();
    assert!(dst.enabled);
}

#[test]
fn apply_plugin_redirects_reenabled_source_is_moved_again() {
    // 使用者手動重新啟用來源後，下次套用再度導向：副本啟用、來源停用。
    let mut reg = PluginRegistry::default();
    reg.plugins.push(test_plugin("src", true, serde_json::json!({})));
    reg.plugins.push(installed("src@corp"));
    let mut redirects = PluginRedirectsSettings::default();
    redirects.redirects.insert("src".to_string(), "src@corp".to_string());
    let mut once = apply(&reg, &redirects);
    once.plugins.iter_mut().find(|p| p.name == "src@corp").unwrap().enabled = false;
    once.plugins.iter_mut().find(|p| p.name == "src").unwrap().enabled = true;

    let out = apply(&once, &redirects);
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

    let out = apply(&reg, &redirects);
    assert_eq!(out.plugins.len(), 1);
    assert_eq!(out.plugins[0].name, "untouched-plugin");
    assert_eq!(out.plugins[0].enabled, false);
}

#[test]
fn apply_plugin_redirects_existing_target_inherits_from_source() {
    // 目標若已存在，以來源外掛的啟用狀態與選項覆蓋。
    let mut reg = PluginRegistry::default();
    reg.plugins.push(test_plugin("src-plugin", true, serde_json::json!({"k": "v"})));
    reg.plugins.push(InstalledPlugin {
        path: Some("/plugins/dst".to_string()),
        ..test_plugin("dst-plugin", false, serde_json::json!({"old": true}))
    });
    let mut redirects = PluginRedirectsSettings::default();
    redirects.redirects.insert("src-plugin".to_string(), "dst-plugin".to_string());

    let out = apply(&reg, &redirects);
    let dst = out
        .plugins
        .iter()
        .find(|p| p.name == "dst-plugin")
        .expect("dst 外掛存在");
    assert_eq!(dst.enabled, true);
    assert_eq!(dst.options, serde_json::json!({"k": "v"}));
}
