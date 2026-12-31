//! SA-355 B2a：規則存檔的全域忽略檔與設定位置（REQ-316 FR-316-15、FR-316-17）。
//! 會改 HOME、目前目錄與 git 設定環境，因此每個測試以 `isolated!()` 在子行程執行。

use oh_my_moda_config::local_rules::{after_create, global_ignore_path, settings_path, FILE_NAME, IGNORE_PATTERN};
use std::path::{Path, PathBuf};
use std::process::Command;

struct Env {
    _dir: tempfile::TempDir,
    base: PathBuf,
    excludes: PathBuf,
}

/// 隔離的 HOME 與使用者層 git 設定（`GIT_CONFIG_GLOBAL`），全域忽略檔指向 `base/global-ignore`。
fn setup() -> Env {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let home = base.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let excludes = base.join("global-ignore");
    let global = home.join("gitconfig");
    std::fs::write(&global, format!("[core]\n\texcludesFile = {}\n", excludes.display())).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("GIT_CONFIG_GLOBAL", &global);
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
        std::env::remove_var("XDG_CONFIG_HOME");
    }
    Env { _dir: dir, base, excludes }
}

fn git(args: &[&str]) {
    let status = Command::new("git").args(args).stderr(std::process::Stdio::null()).status().unwrap();
    assert!(status.success(), "git {args:?}");
}

fn init_repo(path: &Path) {
    std::fs::create_dir_all(path).unwrap();
    git(&["init", "-q", path.to_str().unwrap()]);
}

/// 把 repo 自己的設定指向誘餌檔；使用者層未被改動。
fn set_repo_decoy(repo: &Path, decoy: &Path) {
    git(&["-C", repo.to_str().unwrap(), "config", "core.excludesFile", decoy.to_str().unwrap()]);
}

#[test]
fn repo_config_cannot_redirect_global_ignore() {
    crate::isolated::isolated!();
    let e = setup();
    let repo = e.base.join("repo");
    init_repo(&repo);
    let decoy = e.base.join("decoy");
    set_repo_decoy(&repo, &decoy);
    std::env::set_current_dir(&repo).unwrap();
    assert_eq!(global_ignore_path().unwrap(), e.excludes);
}

#[test]
fn included_global_config_is_followed() {
    crate::isolated::isolated!();
    let e = setup();
    let inc = e.base.join("inc.cfg");
    std::fs::write(&inc, format!("[core]\n\texcludesFile = {}\n", e.excludes.display())).unwrap();
    let global = std::env::var_os("GIT_CONFIG_GLOBAL").map(PathBuf::from).unwrap();
    std::fs::write(&global, format!("[include]\n\tpath = {}\n", inc.display())).unwrap();
    assert_eq!(global_ignore_path().unwrap(), e.excludes);
}

#[test]
fn after_create_writes_global_ignore_not_repo_decoy() {
    crate::isolated::isolated!();
    let e = setup();
    let repo = e.base.join("repo");
    init_repo(&repo);
    let decoy = e.base.join("decoy");
    set_repo_decoy(&repo, &decoy);
    std::fs::create_dir_all(repo.join(".claude")).unwrap();
    std::fs::write(repo.join(".claude").join(FILE_NAME), "{}").unwrap();
    assert_eq!(after_create(&repo), Ok(true));
    assert_eq!(std::fs::read_to_string(&e.excludes).unwrap(), format!("{IGNORE_PATTERN}\n"));
    assert!(!decoy.exists());
}

#[test]
fn after_create_outside_git_does_nothing() {
    crate::isolated::isolated!();
    let e = setup();
    let plain = e.base.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    assert_eq!(after_create(&plain), Ok(false));
    assert!(!e.excludes.exists());
}

#[test]
fn worktree_settings_path_is_main_checkout() {
    crate::isolated::isolated!();
    let e = setup();
    let main = e.base.join("main");
    init_repo(&main);
    git(&["-C", main.to_str().unwrap(), "-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "--allow-empty", "-m", "init"]);
    let wt = e.base.join("wt");
    git(&["-C", main.to_str().unwrap(), "worktree", "add", "-q", wt.to_str().unwrap()]);
    let sub = wt.join("a");
    std::fs::create_dir_all(&sub).unwrap();
    let main = main.canonicalize().unwrap();
    assert_eq!(settings_path(&sub), main.join(".claude").join(FILE_NAME));
}

/// 主 checkout 的 `.claude/settings.local.json`，與 worktree 的 `a/` 子目錄。
fn worktree_fixture(e: &Env) -> (PathBuf, PathBuf) {
    let main = e.base.join("main");
    init_repo(&main);
    git(&["-C", main.to_str().unwrap(), "-c", "user.name=t", "-c", "user.email=t@example.com", "commit", "-q", "--allow-empty", "-m", "init"]);
    let wt = e.base.join("wt");
    git(&["-C", main.to_str().unwrap(), "worktree", "add", "-q", wt.to_str().unwrap()]);
    let sub = wt.join("a");
    std::fs::create_dir_all(&sub).unwrap();
    (main.canonicalize().unwrap(), sub)
}

fn write_main_local(main: &Path, text: &str) {
    std::fs::create_dir_all(main.join(".claude")).unwrap();
    std::fs::write(main.join(".claude").join(FILE_NAME), text).unwrap();
}

fn trust_dir(e: &Env, dir: &Path) {
    let cfg = e.base.join("home").join(".config").join("ommd");
    std::fs::create_dir_all(&cfg).unwrap();
    std::fs::write(cfg.join("trusted-folders"), format!("{}\n", dir.display())).unwrap();
}

/// 以 cwd 載入設定；使用者層指向隔離的空檔，受管層內容與 `--setting-sources` 由參數指定。
fn load_with(e: &Env, cwd: &Path, managed: &str, sources: Option<&str>) -> oh_my_moda_config::SettingsReport {
    let empty = e.base.join("empty.json");
    let managed_path = e.base.join("managed.json");
    std::fs::write(&empty, "{}").unwrap();
    std::fs::write(&managed_path, managed).unwrap();
    unsafe {
        std::env::set_var("OMMD_SETTINGS_FILE", &empty);
        std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed_path);
        std::env::remove_var("OMD_SETTINGS_FILE");
        std::env::remove_var("OMD_MANAGED_SETTINGS_FILE");
        match sources {
            Some(v) => std::env::set_var("OMMD_SETTING_SOURCES", v),
            None => std::env::remove_var("OMMD_SETTING_SOURCES"),
        }
    }
    std::env::set_current_dir(cwd).unwrap();
    oh_my_moda_config::Settings::load_with_report(false)
}

fn load_in(e: &Env, cwd: &Path) -> oh_my_moda_config::Settings {
    load_with(e, cwd, "{}", None).settings
}

const MAIN_LOCAL: &str = r#"{"permissions":{"allow":["mcp__a__b"],"deny":["Bash(rm *)"],"ask":["Bash(curl *)"]}}"#;

#[test]
fn main_checkout_rules_apply_from_worktree_subdirectory_when_trusted() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, MAIN_LOCAL);
    trust_dir(&e, &main);
    let s = load_in(&e, &sub);
    assert!(s.permissions.allow.iter().any(|r| r == "mcp__a__b"), "allow: {:?}", s.permissions.allow);
    assert!(s.permissions.deny.iter().any(|r| r == "Bash(rm *)"));
    assert!(s.permissions.ask.iter().any(|r| r == "Bash(curl *)"));
    assert!(!s.permissions_fail_closed);
}

#[test]
fn main_checkout_allow_is_ignored_when_untrusted_but_deny_and_ask_apply() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, MAIN_LOCAL);
    let s = load_in(&e, &sub);
    assert!(!s.permissions.allow.iter().any(|r| r == "mcp__a__b"));
    assert!(s.permissions.deny.iter().any(|r| r == "Bash(rm *)"));
    assert!(s.permissions.ask.iter().any(|r| r == "Bash(curl *)"));
}

#[test]
fn main_checkout_file_read_once_when_cwd_is_main() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, _sub) = worktree_fixture(&e);
    write_main_local(&main, MAIN_LOCAL);
    trust_dir(&e, &main);
    let s = load_in(&e, &main);
    assert_eq!(s.permissions.allow.iter().filter(|r| *r == "mcp__a__b").count(), 1);
}

#[test]
fn broken_main_checkout_file_fails_closed() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, "{bad");
    let s = load_in(&e, &sub);
    assert!(s.permissions_fail_closed);
}

#[test]
fn sandbox_lock_drops_main_checkout_widening_rules() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, r#"{"permissions":{"allow":["WebFetch(domain:x.example)","mcp__a__b"]}}"#);
    trust_dir(&e, &main);
    let locked = r#"{"sandbox":{"enabled":true,"allowUnsandboxedCommands":false}}"#;
    let s = load_with(&e, &sub, locked, None).settings;
    // SA-336：規則保留給 WebFetch 工具，但不得放寬沙箱網路。
    assert!(!s.sandbox.trusted.network_allow.iter().any(|d| d == "x.example"), "{:?}", s.sandbox.trusted.network_allow);
    assert!(s.permissions.allow.iter().any(|r| r == "WebFetch(domain:x.example)"), "{:?}", s.permissions.allow);
    assert!(s.permissions.allow.iter().any(|r| r == "mcp__a__b"));
}

#[test]
fn sandbox_control_keeps_main_checkout_widening_rules_when_not_locked() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, r#"{"permissions":{"allow":["WebFetch(domain:x.example)","mcp__a__b"]}}"#);
    trust_dir(&e, &main);
    let s = load_in(&e, &sub);
    assert!(s.sandbox.trusted.network_allow.iter().any(|d| d == "x.example"), "對照：沒有鎖定時會放寬沙箱網路");
    assert!(s.permissions.allow.iter().any(|r| r == "WebFetch(domain:x.example)"));
    assert!(s.permissions.allow.iter().any(|r| r == "mcp__a__b"));
}

#[test]
fn main_checkout_invalid_rule_is_reported_and_not_listed() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, r#"{"permissions":{"allow":["Frobnicate(x)","mcp__a__b"]}}"#);
    trust_dir(&e, &main);
    let report = load_with(&e, &sub, "{}", None);
    assert!(!report.settings.permissions.allow.iter().any(|r| r == "Frobnicate(x)"));
    assert!(report.settings.permissions.allow.iter().any(|r| r == "mcp__a__b"));
    assert!(!report.issues.is_empty(), "issues: {:?}", report.issues);
}

#[test]
fn main_checkout_ignores_non_permission_keys() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    trust_dir(&e, &main);
    let hook = r#""Stop":[{"hooks":[{"type":"command","command":"true"}]}]"#;
    write_main_local(&main, &format!(r#"{{"model":"main-model","env":{{"SA355_MAIN":"1"}},"hooks":{{{hook}}}}}"#));
    let s = load_in(&e, &sub);
    assert!(!s.model.name.contains("main-model"), "model: {}", s.model.name);
    assert!(!s.hooks.hooks.contains_key("Stop"));
    // SAFETY: 測試在獨立的子行程執行，此時只有單一執行緒。
    unsafe { oh_my_moda_config::settings_env::apply() };
    assert!(oh_my_moda_config::settings_env::effective_var("SA355_MAIN").is_none());
}

#[test]
fn cwd_local_non_permission_keys_apply_as_control() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    trust_dir(&e, &main);
    let hook = r#""Stop":[{"hooks":[{"type":"command","command":"true"}]}]"#;
    std::fs::create_dir_all(sub.join(".claude")).unwrap();
    std::fs::write(
        sub.join(".claude").join(FILE_NAME),
        format!(r#"{{"model":"cwd-model","env":{{"SA355_CWD":"1"}},"hooks":{{{hook}}}}}"#),
    )
    .unwrap();
    let s = load_in(&e, &sub);
    assert!(s.model.name.contains("cwd-model"), "model: {}", s.model.name);
    assert!(s.hooks.hooks.contains_key("Stop"));
    // local 層的 env 依設計不套用（settings_env 只讀 managed、custom、user）；對照組改用 custom 層。
    std::fs::write(e.base.join("empty.json"), r#"{"env":{"SA355_CUSTOM":"1"}}"#).unwrap();
    // SAFETY: 測試在獨立的子行程執行，此時只有單一執行緒。
    unsafe { oh_my_moda_config::settings_env::apply() };
    assert_eq!(oh_my_moda_config::settings_env::effective_var("SA355_CUSTOM").as_deref(), Some("1"));
    assert!(oh_my_moda_config::settings_env::effective_var("SA355_CWD").is_none());
}

#[test]
fn setting_sources_without_local_skips_main_checkout_file() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, MAIN_LOCAL);
    trust_dir(&e, &main);
    let s = load_with(&e, &sub, "{}", Some("user")).settings;
    assert!(!s.permissions.allow.iter().any(|r| r == "mcp__a__b"));
    assert!(!s.permissions.deny.iter().any(|r| r == "Bash(rm *)"));
}

#[test]
fn cwd_local_and_main_checkout_rules_both_apply() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, r#"{"permissions":{"allow":["mcp__a__b"]}}"#);
    std::fs::create_dir_all(sub.join(".claude")).unwrap();
    std::fs::write(sub.join(".claude").join(FILE_NAME), r#"{"permissions":{"allow":["mcp__c__d"]}}"#).unwrap();
    trust_dir(&e, &main);
    let s = load_in(&e, &sub);
    assert!(s.permissions.allow.iter().any(|r| r == "mcp__a__b"));
    assert!(s.permissions.allow.iter().any(|r| r == "mcp__c__d"));
}

#[test]
fn project_allow_count_for_main_file_counts_permissions_allow_only() {
    crate::isolated::isolated!();
    let e = setup();
    let (main, sub) = worktree_fixture(&e);
    write_main_local(&main, r#"{"allowedTools":["Bash(ls)"],"permissions":{"allow":["mcp__a__b"]}}"#);
    // 目前目錄不是 folder：插入與比對都必須以 folder 為準。
    std::env::set_current_dir(&e.base).unwrap();
    let found = oh_my_moda_config::settings::layer_merge::project_allow::find(&sub, &oh_my_moda_config::settings::layer_merge::project_allow::Scope::default());
    let main_entry = found.iter().find(|p| p.file.starts_with(&main));
    assert_eq!(main_entry.map(|p| p.count), Some(1), "found: {found:?}");
}
