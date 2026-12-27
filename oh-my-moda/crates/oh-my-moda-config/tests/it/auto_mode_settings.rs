//! D-044：settings `autoMode` 規則採 Claude Code 的自然語言字串陣列；舊 struct 格式相容讀入。
//! 經 `load_with_report` 實際載入暫存設定檔；以 ENV_LOCK 串行化本檔各測試（HOME／env 為程序全域）。

use oh_my_moda_config::settings::default_auto_mode_settings;
use oh_my_moda_config::{Settings, SettingsReport};
use serde_json::{json, Value};
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// 以暫存 HOME／settings 檔載入設定（不碰真實 ~/.ommd）。
fn load(file: &str) -> SettingsReport {
    let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let path = dir.path().join("settings.json");
    std::fs::write(&path, file).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("OMMD_SETTINGS_FILE", &path);
        std::env::remove_var("OMD_SETTINGS_FILE");
        std::env::remove_var("OMD_MANAGED_SETTINGS_FILE");
        std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", dir.path().join("absent.json"));
    }
    Settings::load_with_report(false)
}

fn auto_mode_warnings(r: &SettingsReport) -> Vec<&String> {
    r.warnings.iter().filter(|w| w.contains("autoMode")).collect()
}

/// (a) Claude Code 格式（字串陣列）解析成功、無警告、規則字串可取得。
#[test]
fn d044_string_rules_parse_without_warning() {
    crate::isolated::isolated!();
    let r = load(r#"{"autoMode":{"environment":["Trusted repo: github.com/acme"],"soft_deny":["Never push to main"]}}"#);
    assert!(auto_mode_warnings(&r).is_empty(), "{:?}", r.warnings);
    let v = serde_json::to_value(&r.settings.auto_mode).unwrap();
    assert_eq!(v["environment"], json!(["Trusted repo: github.com/acme"]));
    assert_eq!(v["soft_deny"], json!(["Never push to main"]));
}

/// (b) 舊 struct 格式（label／tool／pattern）仍可讀，輸出轉成字串規則。
#[test]
fn d044_legacy_struct_rules_still_read_as_text() {
    crate::isolated::isolated!();
    let r = load(r#"{"autoMode":{"allow":[{"label":"bash:ls","description":"唯讀 ls","tool":"bash","pattern":"ls *"}]}}"#);
    assert!(auto_mode_warnings(&r).is_empty(), "{:?}", r.warnings);
    let v = serde_json::to_value(&r.settings.auto_mode).unwrap();
    let allow = v["allow"].as_array().expect("allow 應為陣列");
    assert_eq!(allow.len(), 1);
    let text = allow[0].as_str().expect("舊格式應輸出為字串");
    assert!(text.starts_with("bash:ls"), "{text}");
    assert!(text.contains("tool=bash") && text.contains("pattern=ls *"), "{text}");
}

/// (c) 混合陣列中一個壞元素只略過該元素並警告（指出分類與索引），其他規則照常生效。
#[test]
fn d044_bad_element_skipped_others_kept() {
    crate::isolated::isolated!();
    let r = load(r#"{"autoMode":{"soft_deny":["Never push to main",42,"Never force push"],"allow":["Read files"]}}"#);
    let warns = auto_mode_warnings(&r);
    assert_eq!(warns.len(), 1, "{:?}", r.warnings);
    assert!(warns[0].contains("soft_deny[1]"), "{}", warns[0]);
    let v = serde_json::to_value(&r.settings.auto_mode).unwrap();
    assert_eq!(v["soft_deny"], json!(["Never push to main", "Never force push"]));
    assert_eq!(v["allow"], json!(["Read files"]));
}

/// (d) 內建預設（`auto-mode defaults` 的資料來源）序列化為字串陣列。
#[test]
fn d044_defaults_serialize_as_string_arrays() {
    crate::isolated::isolated!();
    let v = serde_json::to_value(default_auto_mode_settings()).unwrap();
    for key in ["environment", "allow", "soft_deny", "hard_deny"] {
        let arr = v[key].as_array().unwrap_or_else(|| panic!("{key} 應為陣列"));
        assert!(!arr.is_empty(), "{key} 不應為空");
        assert!(arr.iter().all(Value::is_string), "{key}: {arr:?}");
    }
}
