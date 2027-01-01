use super::*;
use crate::commands::plugin::state::InstalledPlugin;
use std::path::Path;
use std::sync::Arc;

fn agent() -> Agent {
    let model = oh_my_moda_model::moda::ModaModel::new("http://127.0.0.1:9".to_string(), None);
    Agent::new(Arc::new(model), Arc::new(oh_my_moda_config::settings::Settings::default()))
}

/// 建立含單一技能（prompt-only）的外掛目錄，回傳外掛根目錄。
fn plugin_dir(root: &Path, plugin: &str, skill: &str) -> String {
    let dir = root.join(plugin).join(skill);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("SKILL.md"), format!("---\nname: {skill}\ndescription: d092\n---\nbody\n")).unwrap();
    root.join(plugin).to_string_lossy().into_owned()
}

fn entry(name: &str, enabled: bool, path: Option<String>) -> InstalledPlugin {
    InstalledPlugin {
        hooks_notified: None,
        mcp_notified: None,
        name: name.to_string(),
        version: String::new(),
        enabled,
        source: "default".to_string(),
        installed_at: "0".to_string(),
        options: Default::default(),
        redirected_to: None,
        path,
    }
}

fn registry(plugins: Vec<InstalledPlugin>) -> PluginRegistry {
    PluginRegistry { plugins }
}

#[test]
fn enabled_plugin_is_loaded_and_disabled_is_not() {
    let tmp = tempfile::tempdir().unwrap();
    let on = plugin_dir(tmp.path(), "on", "d092-on");
    let off = plugin_dir(tmp.path(), "off", "d092-off");
    let mut a = agent();
    let warnings = load_from_registry(&mut a, &registry(vec![entry("on", true, Some(on)), entry("off", false, Some(off))]));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(a.skill_manager.list_loaded_skills(), vec!["d092-on".to_string()]);
    assert_eq!(a.loaded_plugins.len(), 1);
}

#[test]
fn missing_dir_and_missing_path_only_warn() {
    let tmp = tempfile::tempdir().unwrap();
    let gone = tmp.path().join("gone").to_string_lossy().into_owned();
    let ok = plugin_dir(tmp.path(), "ok", "d092-ok");
    let mut a = agent();
    let reg = registry(vec![entry("gone", true, Some(gone)), entry("legacy", true, None), entry("ok", true, Some(ok))]);
    let warnings = load_from_registry(&mut a, &reg);
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(warnings[0].contains("'gone'") && warnings[1].contains("'legacy'"), "{warnings:?}");
    assert_eq!(a.skill_manager.list_loaded_skills(), vec!["d092-ok".to_string()]);
}

#[test]
fn already_loaded_skill_wins_over_registry() {
    let tmp = tempfile::tempdir().unwrap();
    let explicit = plugin_dir(tmp.path(), "explicit", "d092-dup");
    let installed = plugin_dir(tmp.path(), "installed", "d092-dup");
    let mut a = agent();
    a.load_plugin_dir(&explicit).unwrap();
    let warnings = load_from_registry(&mut a, &registry(vec![entry("installed", true, Some(installed))]));
    assert!(warnings.is_empty(), "skip warning is printed by load_plugin_from: {warnings:?}");
    assert_eq!(a.loaded_plugins.len(), 2, "registry plugin still loads its non-conflicting parts");
    assert!(a.loaded_plugins[1].skills.is_empty(), "only the conflicting skill is skipped");
    assert_eq!(a.skill_manager.list_loaded_skills(), vec!["d092-dup".to_string()], "explicit copy wins");
}

#[test]
fn path_field_round_trips_and_defaults_to_none() {
    let legacy: InstalledPlugin = serde_json::from_str(
        r#"{"name":"x","version":"","enabled":true,"source":"default","installed_at":"0"}"#,
    )
    .unwrap();
    assert_eq!(legacy.path, None);
    let json = serde_json::to_string(&entry("y", true, Some("/p".into()))).unwrap();
    assert!(json.contains(r#""path":"/p""#), "{json}");
}
