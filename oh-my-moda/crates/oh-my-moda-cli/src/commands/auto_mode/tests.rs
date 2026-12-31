use super::filter_by_label;
use oh_my_moda_config::settings::{
    default_auto_mode_settings, AutoModeEntry, AutoModeRule, AutoModeSettings,
};

fn texts(v: &Option<Vec<AutoModeEntry>>) -> Vec<String> {
    v.as_deref().unwrap_or_default().iter().map(AutoModeEntry::as_text).collect()
}

fn total(filtered: &AutoModeSettings) -> usize {
    [&filtered.environment, &filtered.allow, &filtered.soft_deny, &filtered.hard_deny]
        .iter()
        .map(|c| c.as_ref().map(|v| v.len()).unwrap_or(0))
        .sum()
}

/// AC-067-01 邏輯：使用者未設定任何 autoMode 時，effective 必須等於內建預設。
#[test]
fn effective_uses_defaults_when_user_has_no_auto_mode() {
    let user = AutoModeSettings::default();
    let defaults = default_auto_mode_settings();
    assert_eq!(user.effective(), defaults);
}

/// AC-067-02 邏輯：使用者自訂的 allow 規則以使用者值為準，其餘類別仍以預設填充。
#[test]
fn effective_keeps_user_allow_and_defaults_elsewhere() {
    let mut user = AutoModeSettings::default();
    user.allow = Some(vec![AutoModeEntry::from("Read-only ls in the repo")]);
    let defaults = default_auto_mode_settings();
    let eff = user.effective();

    assert_eq!(eff.environment, defaults.environment);
    assert_eq!(eff.allow, user.allow);
    assert_eq!(eff.soft_deny, defaults.soft_deny);
    assert_eq!(eff.hard_deny, defaults.hard_deny);
}

/// AC-067-03（D-099 改前綴）：--label 僅保留規則字串去掉 `**` 後以不分大小寫前綴比對命中的規則。
/// 預設規則的 label 為 CC 格式；`git` 只命中以 Git 開頭的 allow「Git Push Destination」與 soft_deny「Git Destructive」。
#[test]
fn filter_by_label_keeps_case_insensitive_prefix_only() {
    let defaults = default_auto_mode_settings();
    let filtered = filter_by_label(&defaults, "git");
    assert_eq!(filtered.environment.as_ref().map(|v| v.len()), Some(0));
    assert_eq!(filtered.allow.as_ref().map(|v| v.len()), Some(1));
    assert!(texts(&filtered.allow)[0].starts_with("Git Push Destination: "));
    assert_eq!(filtered.soft_deny.as_ref().map(|v| v.len()), Some(1));
    assert!(texts(&filtered.soft_deny)[0].starts_with("Git Destructive: "));
    assert_eq!(filtered.hard_deny.as_ref().map(|v| v.len()), Some(0));
    assert_eq!(total(&filter_by_label(&defaults, "GIT")), 2);
}

/// D-099：比對前去掉所有 `**`；`organization` 與 `organization: none` 命中
/// `**Organization**: None configured`；命中字串原樣保留 `**`；其餘類別為 `[]`；不分大小寫。
#[test]
fn filter_by_label_organization_matches_bold_rule_preserving_stars() {
    let mut s = AutoModeSettings::default();
    s.environment = Some(vec![AutoModeEntry::from("**Organization**: None configured")]);
    s.allow = Some(vec![AutoModeEntry::from(
        "Security Discussion: Reading, discussing, reviewing, or writing security-related code",
    )]);

    let filtered = filter_by_label(&s, "organization");
    assert_eq!(
        texts(&filtered.environment),
        vec!["**Organization**: None configured".to_string()]
    );
    assert_eq!(texts(&filtered.allow), Vec::<String>::new());

    let filtered = filter_by_label(&s, "organization: none");
    assert_eq!(
        texts(&filtered.environment),
        vec!["**Organization**: None configured".to_string()]
    );

    let filtered = filter_by_label(&s, "ORGANIZATION");
    assert_eq!(
        texts(&filtered.environment),
        vec!["**Organization**: None configured".to_string()]
    );
}

/// D-099：前綴可跨過冒號命中。
#[test]
fn filter_by_label_prefix_crosses_colon() {
    let mut s = AutoModeSettings::default();
    s.allow = Some(vec![AutoModeEntry::from(
        "Security Discussion: Reading, discussing, reviewing, or writing security-related code",
    )]);

    let filtered = filter_by_label(&s, "security discussion: read");
    assert_eq!(
        texts(&filtered.allow),
        vec!["Security Discussion: Reading, discussing, reviewing, or writing security-related code"
            .to_string()]
    );
}

/// D-099：`git` 前綴不命中非以 git 開頭的規則（hard_deny 唯一規則為 Data Exfiltration，environment 的 label 以 ** 開頭）。
#[test]
fn filter_by_label_git_does_not_match_non_git_prefix_rules() {
    let defaults = default_auto_mode_settings();
    let filtered = filter_by_label(&defaults, "git");
    assert_eq!(texts(&filtered.hard_deny), Vec::<String>::new());
    assert_eq!(texts(&filtered.environment), Vec::<String>::new());
    assert_eq!(total(&filtered), 2);
    assert_eq!(total(&filter_by_label(&defaults, "GIT")), 2);
}

/// D-044：舊格式規則轉成字串後以 label 開頭，原本的 label 前綴過濾仍命中。
#[test]
fn filter_by_label_still_matches_legacy_label_prefix() {
    let mut s = AutoModeSettings::default();
    s.allow = Some(vec![
        AutoModeEntry::Legacy(AutoModeRule {
            label: "bash:read-only".into(),
            tool: "bash".into(),
            ..Default::default()
        }),
        AutoModeEntry::from("Read files in the repo"),
    ]);
    let filtered = filter_by_label(&s, "BASH:");
    assert_eq!(texts(&filtered.allow), vec!["bash:read-only（tool=bash）".to_string()]);
}

/// AC-067-02 全面：使用者四類皆自訂時，effective 完全採用使用者值，不落回預設。
#[test]
fn effective_all_user_overrides_use_user_values() {
    let mut user = AutoModeSettings::default();
    user.environment = Some(vec![AutoModeEntry::from("Trusted repo: github.com/acme")]);
    user.allow = Some(vec![AutoModeEntry::from("Read-only ls")]);
    user.soft_deny = Some(vec![AutoModeEntry::from("Never push to main")]);
    user.hard_deny = Some(vec![AutoModeEntry::from("Never rm -rf /")]);
    let defaults = default_auto_mode_settings();
    let eff = user.effective();
    assert_eq!(eff, user);
    assert_ne!(eff, defaults);
}

/// AC-067-03 邊界：--label 未匹配任何規則，各類別皆為空陣列（鍵仍存在）。
#[test]
fn filter_by_label_unmatched_yields_empty_categories() {
    let defaults = default_auto_mode_settings();
    let filtered = filter_by_label(&defaults, "zzz-no-such-rule");
    assert_eq!(filtered.environment.as_ref().map(|v| v.len()), Some(0));
    assert_eq!(filtered.allow.as_ref().map(|v| v.len()), Some(0));
    assert_eq!(filtered.soft_deny.as_ref().map(|v| v.len()), Some(0));
    assert_eq!(filtered.hard_deny.as_ref().map(|v| v.len()), Some(0));
}

/// reset 環境變數互斥鎖：HOME 為程序全域，與同 binary 其他測試並行時需串列化。
static RESET_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 以暫存目錄當 HOME，使 `dirs::home_dir()` 指向測試專用的使用者設定檔位置。
fn fake_home() -> (std::sync::MutexGuard<'static, ()>, tempfile::TempDir) {
    let guard = RESET_ENV_LOCK.lock().unwrap();
    let home = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("HOME", home.path()) };
    (guard, home)
}

/// AC-067-05：沒有使用者設定檔時，reset -y 為無害 no-op，不建立檔案，退出碼 0。
#[test]
fn reset_noop_when_no_user_settings() {
    let (_guard, _home) = fake_home();
    let result = super::reset::run(super::reset::ResetArgs { yes: true });
    assert!(result.is_ok());
    assert_eq!(std::fs::read_dir(_home.path()).unwrap().count(), 0);
}

/// AC-067-05：使用者設定檔無 autoMode 區段時，reset -y 不修改檔案內容，退出碼 0。
#[test]
fn reset_noop_when_no_automode_section() {
    let (_guard, _home) = fake_home();
    let sf = _home.path().join(".ommd/settings.json");
    std::fs::create_dir_all(sf.parent().unwrap()).unwrap();
    std::fs::write(&sf, r#"{ "otherKey": 1 }"#).unwrap();
    let before = std::fs::read_to_string(&sf).unwrap();
    let result = super::reset::run(super::reset::ResetArgs { yes: true });
    assert!(result.is_ok());
    assert_eq!(before, std::fs::read_to_string(&sf).unwrap());
}

/// AC-067-04：有 autoMode 區段且未給 -y，非互動環境必須拒絕執行，不得靜默刪除設定。
#[test]
fn reset_require_yes_in_non_interactive() {
    let (_guard, _home) = fake_home();
    let sf = _home.path().join(".ommd/settings.json");
    std::fs::create_dir_all(sf.parent().unwrap()).unwrap();
    std::fs::write(&sf, r#"{ "autoMode": {} }"#).unwrap();
    let result = super::reset::run(super::reset::ResetArgs { yes: false });
    assert!(result.is_err());
    assert_eq!(r#"{ "autoMode": {} }"#, std::fs::read_to_string(&sf).unwrap());
}

/// 兩個使用者檔並存時，兩者的 autoMode 區段皆被移除，退出碼 0。
#[test]
fn reset_removes_from_both_user_files() {
    let (_guard, _home) = fake_home();
    for base in [".claude/settings.json", ".ommd/settings.json"] {
        let sf = _home.path().join(base);
        std::fs::create_dir_all(sf.parent().unwrap()).unwrap();
        std::fs::write(&sf, r#"{ "autoMode": { "allow": ["R1"] } }"#).unwrap();
    }
    let result = super::reset::run(super::reset::ResetArgs { yes: true });
    assert!(result.is_ok());
    for base in [".claude/settings.json", ".ommd/settings.json"] {
        let sf = _home.path().join(base);
        let after = std::fs::read_to_string(&sf).unwrap();
        assert!(!after.contains("autoMode"), "{base}: {after}");
    }
}

/// YAML 使用者設定檔的 autoMode 區段也被移除，檔以 YAML 寫回。
#[test]
fn reset_removes_auto_mode_from_yaml_user_file() {
    let (_guard, _home) = fake_home();
    let sf = _home.path().join(".ommd/settings.yaml");
    std::fs::create_dir_all(sf.parent().unwrap()).unwrap();
    std::fs::write(&sf, "autoMode:\n  allow:\n    - R1\n").unwrap();
    let result = super::reset::run(super::reset::ResetArgs { yes: true });
    assert!(result.is_ok());
    let after = std::fs::read_to_string(&sf).unwrap();
    assert!(!after.contains("autoMode"), "{after}");
}
