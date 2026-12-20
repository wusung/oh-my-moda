//! D-067：default（manual）／acceptEdits／plan 只自動放行工作目錄內的讀取。

use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use tempfile::TempDir;

use super::{glob_base, within_dirs};
use crate::permission::{classify_tool, decide, Decision, ToolClass};
use crate::permission_rules::{evaluate_rules, RuleDecision};
use crate::settings::{PermissionMode, PermissionPrompts};

const PROMPT_MODES: [PermissionMode; 3] =
    [PermissionMode::Manual, PermissionMode::AcceptEdits, PermissionMode::Plan];

fn tmp(prefix: &str) -> TempDir {
    tempfile::Builder::new().prefix(prefix).tempdir().expect("create temp dir")
}

fn canon(p: &Path) -> PathBuf {
    p.canonicalize().expect("canonicalize")
}

fn run(mode: PermissionMode, class: ToolClass, rules: &RuleDecision) -> Decision {
    decide(mode, PermissionPrompts::User, false, class, rules, false, None, "Read(x)")
}

fn unmatched(mode: PermissionMode, class: ToolClass) -> Decision {
    run(mode, class, &RuleDecision::Unmatched)
}

fn classify(tool: &str, args: Value, cwd: &Path) -> ToolClass {
    classify_tool(tool, &args, cwd, None)
}

fn outside(class: &ToolClass) -> bool {
    matches!(class, ToolClass::ReadOutsideWorkingDirs(_))
}

/// (a) cwd 外的 /etc/hostname → Prompt，訊息對標 CC。
#[test]
fn read_outside_cwd_prompts_in_manual_accept_edits_plan() {
    let cwd = tmp("ommd-d067-cwd-");
    let cwd = canon(cwd.path());
    let class = classify("read", json!({ "path": "/etc/hostname" }), &cwd);
    let ToolClass::ReadOutsideWorkingDirs(shown) = class.clone() else { panic!("expected outside: {class:?}") };
    assert!(shown.is_absolute(), "{shown:?}");
    for mode in PROMPT_MODES {
        let Decision::Prompt { reason } = unmatched(mode, class.clone()) else { panic!("{mode:?}: expected Prompt") };
        assert!(reason.contains("requested permissions to read from"), "{mode:?}: {reason}");
        assert_eq!(
            reason,
            format!("ommd requested permissions to read from {}, but you haven't granted it yet.", shown.display())
        );
    }
}

/// (b) cwd 內（含未帶路徑）→ Allow。
#[test]
fn read_inside_cwd_allowed() {
    let cwd = tmp("ommd-d067-cwd-");
    let cwd = canon(cwd.path());
    std::fs::write(cwd.join("a.txt"), "x").unwrap();
    let abs = cwd.join("a.txt");
    let cases = [
        ("read", json!({ "path": "a.txt" })),
        ("read", json!({ "file_path": abs.to_str().unwrap() })),
        ("read", json!({})),
        ("grep", json!({ "pattern": "x", "path": "." })),
        ("grep", json!({ "pattern": "x" })),
        ("glob", json!({ "pattern": "*.txt" })),
        ("glob", json!({ "pattern": "**/*.rs", "path": "sub" })),
    ];
    for (tool, args) in cases {
        let class = classify(tool, args.clone(), &cwd);
        assert_eq!(class, ToolClass::ReadOnly, "{tool} {args}");
        for mode in PROMPT_MODES {
            assert_eq!(unmatched(mode, class.clone()), Decision::Allow, "{mode:?} {tool} {args}");
        }
    }
}

/// `file_path` 也要檢查（read 相容鍵）。
#[test]
fn read_file_path_key_checked() {
    let cwd = tmp("ommd-d067-cwd-");
    let cwd = canon(cwd.path());
    assert!(outside(&classify("read", json!({ "file_path": "/etc/hostname" }), &cwd)));
}

/// (c) additionalDirectories 內 → 範圍內。
#[test]
fn additional_directories_inside() {
    let cwd = tmp("ommd-d067-cwd-");
    let extra = tmp("ommd-d067-extra-");
    let cwd = canon(cwd.path());
    let extra = canon(extra.path());
    let dirs = vec![cwd.clone(), extra.clone()];
    assert!(within_dirs(&extra.join("data.txt"), &cwd, &dirs));
    assert!(within_dirs(Path::new(glob_base(&format!("{}/**/*.md", extra.display()))), &cwd, &dirs));
    assert!(!within_dirs(&extra.join("data.txt"), &cwd, &[cwd.clone()]));
}

/// (d) Auto／BypassPermissions 下 cwd 外 → Allow；DontAsk 沿用拒絕。
#[test]
fn auto_and_bypass_allow_outside_reads() {
    let class = ToolClass::ReadOutsideWorkingDirs(PathBuf::from("/etc/hostname"));
    assert_eq!(unmatched(PermissionMode::Auto, class.clone()), Decision::Allow);
    assert_eq!(unmatched(PermissionMode::BypassPermissions, class.clone()), Decision::Allow);
    assert!(matches!(unmatched(PermissionMode::DontAsk, class), Decision::Deny { .. }));
}

/// (e) glob pattern：絕對路徑 → 取萬用字元前目錄判斷；相對 → cwd 內。
#[test]
fn glob_pattern_base_directory() {
    let cwd = tmp("ommd-d067-cwd-");
    let cwd = canon(cwd.path());
    assert_eq!(glob_base("/etc/*.conf"), "/etc");
    assert_eq!(glob_base("src/**/*.rs"), "src");
    assert_eq!(glob_base("/*"), "/");
    assert_eq!(glob_base("*.rs"), "");
    assert!(outside(&classify("glob", json!({ "pattern": "/etc/*.conf" }), &cwd)));
    assert_eq!(classify("glob", json!({ "pattern": "src/**/*.rs" }), &cwd), ToolClass::ReadOnly);
    assert!(outside(&classify("glob", json!({ "pattern": "*.rs", "path": "/etc" }), &cwd)));
}

/// (f) grep 的 path 以 `../` 跳出 cwd → 範圍外。
#[test]
fn grep_dotdot_escape_outside() {
    let cwd = tmp("ommd-d067-cwd-");
    let cwd = canon(cwd.path());
    let class = classify("grep", json!({ "pattern": "x", "path": "../" }), &cwd);
    assert_eq!(class, ToolClass::ReadOutsideWorkingDirs(cwd.parent().unwrap().to_path_buf()));
    assert!(outside(&classify("grep", json!({ "pattern": "x", "path": "sub/../../x" }), &cwd)));
}

/// (g) cwd 內指向 cwd 外的 symlink → 範圍外。
#[cfg(unix)]
#[test]
fn symlink_to_outside_is_outside() {
    let cwd = tmp("ommd-d067-cwd-");
    let other = tmp("ommd-d067-out-");
    let cwd = canon(cwd.path());
    let other = canon(other.path());
    std::fs::write(other.join("secret.txt"), "S").unwrap();
    std::os::unix::fs::symlink(other.join("secret.txt"), cwd.join("link.txt")).unwrap();
    std::os::unix::fs::symlink(&other, cwd.join("dir-link")).unwrap();
    let class = classify("read", json!({ "path": "link.txt" }), &cwd);
    assert_eq!(class, ToolClass::ReadOutsideWorkingDirs(other.join("secret.txt")));
    assert!(matches!(unmatched(PermissionMode::Manual, class), Decision::Prompt { .. }));
    assert!(outside(&classify("grep", json!({ "pattern": "S", "path": "dir-link" }), &cwd)));
    assert!(outside(&classify("glob", json!({ "pattern": "dir-link/*.txt" }), &cwd)));
}

/// (h) allow 規則 `Read(/etc/**)` 命中 → Allow；deny 規則仍優先。
#[test]
fn allow_rule_grants_and_deny_wins() {
    let class = ToolClass::ReadOutsideWorkingDirs(PathBuf::from("/etc/hostname"));
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let allow = evaluate_rules(&s(&["Read(/etc/**)"]), &[], &[], "Read", Some("/etc/hostname"));
    assert!(matches!(allow, RuleDecision::Allow(_)), "{allow:?}");
    let both = evaluate_rules(&s(&["Read(/etc/**)"]), &[], &s(&["Read(/etc/**)"]), "Read", Some("/etc/hostname"));
    assert!(matches!(both, RuleDecision::Deny(_)), "{both:?}");
    for mode in PROMPT_MODES {
        assert_eq!(run(mode, class.clone(), &allow), Decision::Allow, "{mode:?}");
        assert!(matches!(run(mode, class.clone(), &both), Decision::Deny { .. }), "{mode:?}");
    }
}

/// `~` 開頭但沒有 home → fail-closed 範圍外。
#[test]
fn tilde_without_home_is_outside() {
    let cwd = tmp("ommd-d067-cwd-");
    let cwd = canon(cwd.path());
    assert!(outside(&classify("read", json!({ "path": "~/x" }), &cwd)));
    let home = tmp("ommd-d067-home-");
    let home = canon(home.path());
    let class = classify_tool("glob", &json!({ "pattern": "~/*.md" }), &cwd, Some(&home));
    assert_eq!(class, ToolClass::ReadOutsideWorkingDirs(home));
}
