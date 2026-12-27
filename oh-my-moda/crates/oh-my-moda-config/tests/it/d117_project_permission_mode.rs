//! D-117（REQ-293 FR-293-13／REQ-289 FR-289-03）：專案層設定不得放寬權限模式。
//! 經 `load_with_report` 載入隔離 HOME 與 cwd 下的真實檔名；以 ENV_LOCK 串行化（會改 cwd 與環境變數）。

use oh_my_moda_config::settings::PermissionPrompts;
use oh_my_moda_config::{PermissionMode, Settings, SettingsReport};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

const USER: &str = "home/.ommd/settings.json";
const USER_CLAUDE: &str = "home/.claude/settings.json";
const PROJECT_FILES: [&str; 3] =
    ["proj/ommd.json", "proj/.claude/settings.json", "proj/.claude/settings.local.json"];

/// 暫存目錄：`home/`（HOME）、`proj/`（cwd）、`managed.json`。
struct Sandbox(tempfile::TempDir);

impl Sandbox {
    fn new(files: &[(&str, &str)]) -> Self {
        let sb = Self(tempfile::tempdir().unwrap());
        for d in ["home/.ommd", "home/.claude", "proj/.claude"] {
            std::fs::create_dir_all(sb.path(d)).unwrap();
        }
        std::fs::write(sb.path("managed.json"), "{}").unwrap();
        for (name, body) in files {
            std::fs::write(sb.path(name), body).unwrap();
        }
        sb
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.0.path().join(rel)
    }

    fn load_from(&self, cwd: &str, custom: Option<&Path>) -> SettingsReport {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let old = std::env::current_dir().unwrap();
        std::env::set_current_dir(self.path(cwd)).unwrap();
        unsafe {
            std::env::set_var("HOME", self.path("home"));
            std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"));
            for k in ["OMMD_SETTINGS_FILE", "OMD_SETTINGS_FILE", "OMMD_SETTING_SOURCES"] {
                std::env::remove_var(k);
            }
            if let Some(p) = custom {
                std::env::set_var("OMMD_SETTINGS_FILE", p);
            }
        }
        let report = Settings::load_with_report(false);
        std::env::set_current_dir(old).unwrap();
        report
    }

    fn load(&self) -> SettingsReport {
        self.load_from("proj", None)
    }
}

fn perm(key: &str, value: &str) -> String {
    format!(r#"{{"permissions":{{"{key}":"{value}"}}}}"#)
}

/// 恰好一行警告，且含檔名、鍵、值與替代寫法。
fn assert_one_warning(r: &SettingsReport, file: &str, parts: &[&str]) {
    assert_eq!(r.warnings.len(), 1, "{file}: {:?}", r.warnings);
    let w = &r.warnings[0];
    assert!(!w.contains('\n'), "{w}");
    let name = file.strip_prefix("proj/").unwrap();
    for p in parts.iter().chain(&[name, "--permission-mode", "~/.ommd/settings.json"]) {
        assert!(w.contains(p), "缺少 {p}：{w}");
    }
}

#[test]
fn project_mode_ignored_and_falls_back_to_default() {
    crate::isolated::isolated!();
    for file in PROJECT_FILES {
        for key in ["defaultMode", "mode"] {
            for value in ["bypassPermissions", "BypassPermissions", "auto", "Auto"] {
                let r = Sandbox::new(&[(file, &perm(key, value))]).load();
                assert_eq!(r.settings.permissions.mode, PermissionMode::Manual, "{file} {key}={value}");
                assert_one_warning(&r, file, &[&format!("permissions.{key}"), value]);
                assert!(!r.settings.permissions_fail_closed);
            }
        }
    }
}

#[test]
fn yaml_project_files_are_guarded() {
    crate::isolated::isolated!();
    for file in ["proj/ommd.yaml", "proj/ommd.yml", "proj/.claude/settings.yaml", "proj/.claude/settings.yml"] {
        let r = Sandbox::new(&[(file, "permissions:\n  defaultMode: auto\n")]).load();
        assert_eq!(r.settings.permissions.mode, PermissionMode::Manual, "{file}");
        assert_one_warning(&r, file, &["permissions.defaultMode"]);
    }
}

#[test]
fn project_mode_ignored_keeps_lower_layer_value() {
    crate::isolated::isolated!();
    for file in PROJECT_FILES {
        for value in ["bypassPermissions", "auto"] {
            let r = Sandbox::new(&[(file, &perm("defaultMode", value)), (USER, &perm("defaultMode", "acceptEdits"))]).load();
            assert_eq!(r.settings.permissions.mode, PermissionMode::AcceptEdits, "{file} {value}");
            assert_one_warning(&r, file, &[value]);
        }
    }
    // local 被忽略時，較低的專案層值仍生效。
    let r = Sandbox::new(&[
        ("proj/.claude/settings.local.json", &perm("defaultMode", "auto")),
        ("proj/ommd.json", &perm("defaultMode", "plan")),
    ])
    .load();
    assert_eq!(r.settings.permissions.mode, PermissionMode::Plan);
}

#[test]
fn project_prompts_auto_ignored() {
    crate::isolated::isolated!();
    for file in PROJECT_FILES {
        for value in ["auto", "Auto"] {
            let r = Sandbox::new(&[(file, &perm("prompts", value))]).load();
            assert_eq!(r.settings.permissions.prompts, PermissionPrompts::User, "{file}");
            assert_one_warning(&r, file, &["permissions.prompts", value]);
        }
        let r = Sandbox::new(&[(file, &perm("prompts", "auto")), (USER, &perm("prompts", "none"))]).load();
        assert_eq!(r.settings.permissions.prompts, PermissionPrompts::Deny, "{file}");
        assert_one_warning(&r, file, &["permissions.prompts"]);
    }
}

#[test]
fn multiple_ignored_keys_share_one_line_and_other_keys_survive() {
    crate::isolated::isolated!();
    let body = r#"{"permissions":{"mode":"plan","defaultMode":"bypassPermissions","prompts":"auto","deny":["WebFetch"]}}"#;
    let r = Sandbox::new(&[("proj/ommd.json", body)]).load();
    let p = &r.settings.permissions;
    assert_eq!((p.mode, p.prompts), (PermissionMode::Manual, PermissionPrompts::User));
    assert_eq!(p.deny, vec!["WebFetch"]);
    assert_one_warning(&r, "proj/ommd.json", &["permissions.defaultMode", "permissions.prompts"]);
}

#[test]
fn user_layer_values_take_effect() {
    crate::isolated::isolated!();
    for (value, want) in [("bypassPermissions", PermissionMode::BypassPermissions), ("auto", PermissionMode::Auto)] {
        for file in [USER, USER_CLAUDE] {
            let r = Sandbox::new(&[(file, &perm("defaultMode", value))]).load();
            assert_eq!(r.settings.permissions.mode, want, "{file}");
            assert!(r.warnings.is_empty(), "{:?}", r.warnings);
        }
    }
    let r = Sandbox::new(&[(USER, &perm("prompts", "auto"))]).load();
    assert_eq!(r.settings.permissions.prompts, PermissionPrompts::Auto);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
}

#[test]
fn settings_flag_file_inside_repo_takes_effect() {
    crate::isolated::isolated!();
    // `ommd.json` 同時是專案候選檔：明示指定後算使用者層，不得警告。
    for file in ["proj/ci.json", "proj/ommd.json"] {
        let sb = Sandbox::new(&[(file, &perm("defaultMode", "bypassPermissions"))]);
        let relative = Path::new(file).file_name().unwrap();
        for custom in [sb.path(file), PathBuf::from(relative)] {
            let r = sb.load_from("proj", Some(&custom));
            assert_eq!(r.settings.permissions.mode, PermissionMode::BypassPermissions, "{custom:?}");
            assert!(r.warnings.is_empty(), "{:?}", r.warnings);
        }
    }
}

#[test]
fn managed_value_takes_effect() {
    crate::isolated::isolated!();
    let r = Sandbox::new(&[
        ("managed.json", &perm("defaultMode", "bypassPermissions")),
        ("proj/ommd.json", &perm("defaultMode", "plan")),
    ])
    .load();
    assert_eq!(r.settings.permissions.mode, PermissionMode::BypassPermissions);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
}

#[test]
fn home_as_cwd_keeps_user_settings() {
    crate::isolated::isolated!();
    let sb = Sandbox::new(&[(USER_CLAUDE, &perm("defaultMode", "bypassPermissions"))]);
    let r = sb.load_from("home", None);
    assert_eq!(r.settings.permissions.mode, PermissionMode::BypassPermissions);
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
}

#[cfg(unix)]
#[test]
fn symlinked_project_file_is_still_project_layer() {
    crate::isolated::isolated!();
    let sb = Sandbox::new(&[("home/elsewhere.json", &perm("defaultMode", "bypassPermissions"))]);
    std::os::unix::fs::symlink(sb.path("home/elsewhere.json"), sb.path("proj/ommd.json")).unwrap();
    let r = sb.load();
    assert_eq!(r.settings.permissions.mode, PermissionMode::Manual);
    assert_one_warning(&r, "proj/ommd.json", &["bypassPermissions"]);
}

#[test]
fn other_project_values_still_apply() {
    crate::isolated::isolated!();
    for file in PROJECT_FILES {
        for (value, want) in [
            ("plan", PermissionMode::Plan),
            ("acceptEdits", PermissionMode::AcceptEdits),
            ("default", PermissionMode::Manual),
            ("dontAsk", PermissionMode::DontAsk),
        ] {
            let user = perm("defaultMode", "bypassPermissions");
            let r = Sandbox::new(&[(file, &perm("defaultMode", value)), (USER, &user)]).load();
            assert_eq!(r.settings.permissions.mode, want, "{file} {value}");
            assert!(r.warnings.is_empty(), "{:?}", r.warnings);
        }
        for (value, want) in [("none", PermissionPrompts::Deny), ("host", PermissionPrompts::User)] {
            let r = Sandbox::new(&[(file, &perm("prompts", value)), (USER, &perm("prompts", "auto"))]).load();
            assert_eq!(r.settings.permissions.prompts, want, "{file} {value}");
            assert!(r.warnings.is_empty(), "{:?}", r.warnings);
        }
    }
}
