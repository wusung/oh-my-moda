//! D-192 補修（REQ-067 AC-067-13、16）：`auto-mode reset` 只動使用者設定檔，managed 與 `--settings` 不動。
//! 真實執行 `ommd auto-mode reset -y`，檢查設定檔內容、標準輸出與退出碼。
#![cfg(unix)]

use crate::d151_support::Sandbox;
use serde_json::{json, Value};

fn layer(category: &str, rules: Value) -> Value {
    json!({"autoMode": {category: rules}})
}

fn read_auto_mode(sb: &Sandbox, rel: &str) -> Option<Value> {
    serde_json::from_str::<Value>(&sb.read(rel))
        .ok()
        .and_then(|v| v.get("autoMode").cloned())
}

fn write_raw(sb: &Sandbox, rel: &str, text: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn reset_removes_auto_mode_from_user_settings_file() {
    crate::isolated::isolated!();
    // AC-067-13：reset 移除 ~/.ommd/settings.json 的 autoMode 區段，退出碼 0。
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["R1", "$defaults"])));
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert!(run.stdout.contains("移除 autoMode"), "{}", run.all());
    assert_eq!(read_auto_mode(&sb, "home/.ommd/settings.json"), None);
}

#[test]
fn reset_does_not_touch_settings_file_without_user_files() {
    crate::isolated::isolated!();
    // AC-067-16：沒有使用者設定檔時，--settings（OMMD_SETTINGS_FILE）不得被修改。
    let mut sb = Sandbox::new();
    sb.write("custom.json", &layer("allow", json!(["F1"])));
    sb.set(
        "OMMD_SETTINGS_FILE",
        &sb.path("custom.json").display().to_string(),
    );
    let before = sb.read("custom.json");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert_eq!(sb.read("custom.json"), before);
    assert!(run.stdout.contains("使用者設定檔不存在"), "{}", run.all());
}

#[test]
fn reset_does_not_touch_settings_file_when_user_file_exists() {
    crate::isolated::isolated!();
    // AC-067-16：有使用者檔時，--settings 檔仍不動，只移除使用者檔的 autoMode。
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["U1"])));
    sb.write("custom.json", &layer("allow", json!(["F1"])));
    sb.set(
        "OMMD_SETTINGS_FILE",
        &sb.path("custom.json").display().to_string(),
    );
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert_eq!(read_auto_mode(&sb, "home/.ommd/settings.json"), None);
    assert_eq!(
        read_auto_mode(&sb, "custom.json"),
        Some(json!({"allow": ["F1"]}))
    );
}

#[test]
fn reset_keeps_managed_rules_effective() {
    crate::isolated::isolated!();
    // AC-067-16：managed 的 autoMode 重置後仍有效，managed 檔不被修改。
    let mut sb = Sandbox::new();
    sb.write("managed.json", &layer("hard_deny", json!(["M1"])));
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["U1"])));
    let before = sb.read("managed.json");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert!(run.stdout.contains("仍然有效"), "{}", run.all());
    assert_eq!(sb.read("managed.json"), before);
}

#[test]
fn reset_removes_from_both_user_files() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    sb.write("home/.claude/settings.json", &layer("environment", json!(["C1"])));
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["O1"])));
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert_eq!(read_auto_mode(&sb, "home/.claude/settings.json"), None);
    assert_eq!(read_auto_mode(&sb, "home/.ommd/settings.json"), None);
}

#[test]
fn reset_handles_yaml_user_file() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    write_raw(&sb, "home/.ommd/settings.yaml", "autoMode:\n  allow:\n    - Y1\n");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    let text = sb.read("home/.ommd/settings.yaml");
    assert!(!text.contains("autoMode"), "{}", text);
}
