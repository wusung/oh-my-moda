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

/// T1：寫入後權限與原檔相同（0600→仍 0600，0640→仍 0640；暫存檔建立時即鎖定原檔權限）。
#[test]
fn t1_keeps_file_permissions() {
    crate::isolated::isolated!();
    for mode in [0o600, 0o640] {
        let mut sb = Sandbox::new();
        sb.write("home/.ommd/settings.json", &layer("allow", json!(["U1"])));
        set_mode(&sb, "home/.ommd/settings.json", mode);
        let run = sb.run(&["auto-mode", "reset", "-y"]);
        assert!(run.ok, "mode={mode:o} {}", run.all());
        assert_eq!(
            file_mode(&sb, "home/.ommd/settings.json") & 0o777,
            mode,
            "mode={mode:o}"
        );
        assert_eq!(read_auto_mode(&sb, "home/.ommd/settings.json"), None);
    }
}

fn set_mode(sb: &Sandbox, rel: &str, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(sb.path(rel), std::fs::Permissions::from_mode(mode)).unwrap();
}

fn file_mode(sb: &Sandbox, rel: &str) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    sb.path(rel).metadata().unwrap().permissions().mode()
}

/// T2：設定檔是符號連結 → 連結還在，指向的檔已移除 autoMode。
#[test]
fn t2_symlink_preserved_and_target_rewritten() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    sb.write("dot/s.json", &layer("allow", json!(["U1"])));
    let link = sb.path("home/.ommd/settings.json");
    let target = sb.path("dot/s.json");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(target, &link).unwrap();
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert!(
        std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink(),
        "{}",
        run.all()
    );
    assert_eq!(read_auto_mode(&sb, "dot/s.json"), None);
}

/// T3：YAML 有註解 → 非零結束碼、檔案逐位元不變；字串值含 `#` 不是註解 → 正常移除。
#[test]
fn t3_yaml_comment_rejected_hash_in_string_ok() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    write_raw(&sb, "home/.ommd/settings.yaml", "# my note\nmodel: m\nautoMode:\n  allow: [Y1]\n");
    let before = sb.read("home/.ommd/settings.yaml");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(!run.ok, "{}", run.all());
    assert_eq!(sb.read("home/.ommd/settings.yaml"), before);

    write_raw(&sb, "home/.ommd/settings.yaml", "model: 'a # b'\nautoMode:\n  allow: [Y1]\n");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert!(!sb.read("home/.ommd/settings.yaml").contains("autoMode"));
}

/// T3b：`don't` 內的撇號不得開啟單引號模式並遮蔽後續的 `#` 註解。
/// `don't # 註解` 仍須被偵測為含註解而拒絕寫入；`don't` 無註解則不得誤判。
#[test]
fn t3b_dont_apostrophe_does_not_hide_comment() {
    crate::isolated::isolated!();

    // 撇號後仍有 `#` 註解 → 必須偵測出註解、拒絕寫入、檔案不變。
    let mut sb = Sandbox::new();
    write_raw(
        &sb,
        "home/.ommd/settings.yaml",
        "model: don't # my note\nautoMode:\n  allow: [Y1]\n",
    );
    let before = sb.read("home/.ommd/settings.yaml");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(!run.ok, "don't # 註解應被偵測：{}", run.all());
    assert_eq!(sb.read("home/.ommd/settings.yaml"), before);

    // 撇號但沒有註解 → 不得誤判，正常移除 autoMode。
    write_raw(
        &sb,
        "home/.ommd/settings.yaml",
        "model: don't\nautoMode:\n  allow: [Y1]\n",
    );
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "don't 無註解應正常重設：{}", run.all());
    assert!(!sb.read("home/.ommd/settings.yaml").contains("autoMode"));
}

/// T4：一個 JSON 可處理、另一個 YAML 有註解 → 兩檔都不變、非零結束碼。
#[test]
fn t4_one_yaml_comment_blocks_all_files() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["U1"])));
    write_raw(&sb, "home/.claude/settings.yaml", "# note\nautoMode:\n  allow: [C1]\n");
    let json_before = sb.read("home/.ommd/settings.json");
    let yaml_before = sb.read("home/.claude/settings.yaml");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(!run.ok, "{}", run.all());
    assert_eq!(sb.read("home/.ommd/settings.json"), json_before);
    assert_eq!(sb.read("home/.claude/settings.yaml"), yaml_before);
}

/// T5：`--settings` 指向使用者檔 → 視為使用者檔，`autoMode` 移除，輸出沒有「仍然有效」。
#[test]
fn t5_settings_points_to_user_file() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["U1"])));
    sb.set(
        "OMMD_SETTINGS_FILE",
        &sb.path("home/.ommd/settings.json").display().to_string(),
    );
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert_eq!(read_auto_mode(&sb, "home/.ommd/settings.json"), None);
    assert!(!run.stdout.contains("仍然有效"), "{}", run.all());
    assert!(run.stdout.contains("移除 autoMode"), "{}", run.all());
}

/// T6：使用者檔沒有 autoMode、managed 有 → 不改檔、exit 0、有「仍然有效」說明。
#[test]
fn t6_user_file_without_auto_mode_managed_still_effective() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &json!({"model": "m"}));
    sb.write("managed.json", &layer("allow", json!(["M1"])));
    let before = sb.read("managed.json");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(run.ok, "{}", run.all());
    assert_eq!(sb.read("managed.json"), before);
    assert!(run.stdout.contains("仍然有效"), "{}", run.all());
}

/// T7：兩個使用者檔，其中一個不是合法 JSON → 非零結束碼，兩檔都不變。
#[test]
fn t7_invalid_json_aborts_and_changes_nothing() {
    crate::isolated::isolated!();
    let mut sb = Sandbox::new();
    sb.write("home/.ommd/settings.json", &layer("allow", json!(["U1"])));
    write_raw(&sb, "home/.claude/settings.json", "{bad");
    let json_before = sb.read("home/.ommd/settings.json");
    let claude_before = sb.read("home/.claude/settings.json");
    let run = sb.run(&["auto-mode", "reset", "-y"]);
    assert!(!run.ok, "{}", run.all());
    assert_eq!(sb.read("home/.ommd/settings.json"), json_before);
    assert_eq!(sb.read("home/.claude/settings.json"), claude_before);
}
