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

/// 以 cwd 載入設定；使用者層與受管層都指向隔離的空檔。
fn load_in(e: &Env, cwd: &Path) -> oh_my_moda_config::Settings {
    let empty = e.base.join("empty.json");
    let managed = e.base.join("managed.json");
    std::fs::write(&empty, "{}").unwrap();
    std::fs::write(&managed, "{}").unwrap();
    unsafe {
        std::env::set_var("OMMD_SETTINGS_FILE", &empty);
        std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed);
        std::env::remove_var("OMD_SETTINGS_FILE");
        std::env::remove_var("OMD_MANAGED_SETTINGS_FILE");
    }
    std::env::set_current_dir(cwd).unwrap();
    oh_my_moda_config::Settings::load_with_report(false).settings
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
