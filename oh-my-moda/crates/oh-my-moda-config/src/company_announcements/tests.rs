use super::*;
use std::env;

#[test]
fn load_merges_managed_first_then_user_layer() {
    let dir = tempfile::tempdir().unwrap();
    let managed = dir.path().join("managed.json");
    std::fs::write(&managed, r#"{"companyAnnouncements": ["M1", "M2"]}"#).unwrap();
    unsafe { env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed) };

    let home = dir.path().join("home");
    std::fs::create_dir_all(home.join(".claude")).unwrap();
    std::fs::write(
        home.join(".claude/settings.json"),
        r#"{"companyAnnouncements": ["U1", "M1", "  "]}"#,
    ).unwrap();
    unsafe { env::set_var("HOME", &home) };

    let got = load();
    // managed 在前：M1, M2；user 層：U1（M1 重複被去掉，"  " 空白被去掉）
    assert_eq!(got, vec!["M1", "M2", "U1"]);
}

#[test]
fn non_array_value_and_non_string_items_are_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let managed = dir.path().join("managed.json");
    std::fs::write(&managed, r#"{"companyAnnouncements": 7}"#).unwrap();
    unsafe { env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed) };
    assert_eq!(load(), Vec::<String>::new());

    std::fs::write(&managed, r#"{"companyAnnouncements": ["S", 5, true, "T"]}"#).unwrap();
    unsafe { env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed) };
    assert_eq!(load(), vec!["S", "T"]);
}
