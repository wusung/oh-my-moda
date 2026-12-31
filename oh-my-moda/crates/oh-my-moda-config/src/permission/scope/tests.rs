//! D-066：acceptEdits 只自動放行工作目錄內的 write／edit。

use std::path::{Path, PathBuf};

use serde_json::json;
use tempfile::TempDir;

use super::{accept_edits_decision, classify_file_edit, resolve, within_dirs};
use crate::permission::{classify_tool, decide, Decision, ToolClass};
use crate::permission_rules::RuleDecision;
use crate::settings::{PermissionMode, PermissionPrompts};

fn tmp(prefix: &str) -> TempDir {
    tempfile::Builder::new().prefix(prefix).tempdir().expect("create temp dir")
}

fn canon(p: &Path) -> PathBuf {
    p.canonicalize().expect("canonicalize")
}

fn accept_edits(class: ToolClass) -> Decision {
    decide(
        PermissionMode::AcceptEdits,
        PermissionPrompts::User,
        false,
        class,
        &RuleDecision::Unmatched,
        false,
        None,
        "Write(x)",
    )
}

#[test]
fn write_edit_inside_cwd_allowed() {
    let cwd = tmp("ommd-d066-cwd-");
    let cwd = canon(cwd.path());
    for tool in ["write", "edit"] {
        for p in ["new.txt", "sub/dir/new.txt", cwd.join("a.txt").to_str().unwrap()] {
            let class = classify_tool(tool, &json!({ "path": p }), &cwd, None, true);
            assert_eq!(class, ToolClass::FileEdit, "{tool} {p}");
            assert_eq!(accept_edits(class), Decision::Allow, "{tool} {p}");
        }
    }
}

#[test]
fn write_edit_outside_cwd_prompts_with_cc_text() {
    let cwd = tmp("ommd-d066-cwd-");
    let other = tmp("ommd-d066-out-");
    let cwd = canon(cwd.path());
    let target = canon(other.path()).join("w.txt");
    for tool in ["write", "edit"] {
        let class = classify_tool(tool, &json!({ "path": target.to_str().unwrap() }), &cwd, None, true);
        assert_eq!(class, ToolClass::FileEditOutsideWorkingDirs(target.clone()), "{tool}");
        let Decision::Prompt { reason } = accept_edits(class) else { panic!("{tool}: expected Prompt") };
        assert_eq!(
            reason,
            format!("ommd requested permissions to write to {}, but you haven't granted it yet.", target.display())
        );
    }
}

#[test]
fn file_path_key_also_checked() {
    let cwd = tmp("ommd-d066-cwd-");
    let other = tmp("ommd-d066-out-");
    let cwd = canon(cwd.path());
    let target = canon(other.path()).join("w.txt");
    let class = classify_tool("write", &json!({ "file_path": target.to_str().unwrap() }), &cwd, None, true);
    assert!(matches!(class, ToolClass::FileEditOutsideWorkingDirs(_)));
}

/// NotebookEdit 的分類依據 `notebook_path`，忽略 `path` 欄位。
#[test]
fn notebookedit_uses_notebook_path() {
    let cwd = tmp("ommd-scope-nb-");
    let other = tmp("ommd-scope-nb-out-");
    let cwd = canon(cwd.path());
    let target = canon(other.path()).join("n.ipynb");
    let class = classify_file_edit("NotebookEdit", &json!({ "notebook_path": target.to_str().unwrap() }), &cwd);
    assert_eq!(class, ToolClass::FileEditOutsideWorkingDirs(target.clone()));

    // notebook_path 在 cwd 內時放行，`path` 欄位被忽略
    let class = classify_file_edit(
        "NotebookEdit",
        &json!({ "notebook_path": "n.ipynb", "path": "/etc/passwd" }),
        &cwd,
    );
    assert_eq!(class, ToolClass::FileEdit);
}

#[test]
fn additional_directories_allowed() {
    let cwd = tmp("ommd-d066-cwd-");
    let extra = tmp("ommd-d066-extra-");
    let cwd = canon(cwd.path());
    let extra = canon(extra.path());
    let dirs = vec![cwd.clone(), extra.clone()];
    assert!(within_dirs(&extra.join("x.txt"), &cwd, &dirs));
    assert!(within_dirs(&extra.join("new/deep/x.txt"), &cwd, &dirs));
    assert!(!within_dirs(&extra.join("x.txt"), &cwd, &[cwd.clone()]));
}

#[test]
fn dotdot_escape_outside() {
    let cwd = tmp("ommd-d066-cwd-");
    let cwd = canon(cwd.path());
    let dirs = vec![cwd.clone()];
    assert!(!within_dirs(Path::new("../escape.txt"), &cwd, &dirs));
    assert!(!within_dirs(Path::new("missing/../../escape.txt"), &cwd, &dirs));
    assert!(!within_dirs(&cwd.join("a/../../escape.txt"), &cwd, &dirs));
    assert!(within_dirs(Path::new("a/../b.txt"), &cwd, &dirs));
    let class = classify_tool("write", &json!({ "path": "../escape.txt" }), &cwd, None, true);
    assert!(matches!(class, ToolClass::FileEditOutsideWorkingDirs(_)));
}

#[cfg(unix)]
#[test]
fn symlink_to_outside_prompts() {
    let cwd = tmp("ommd-d066-cwd-");
    let other = tmp("ommd-d066-out-");
    let cwd = canon(cwd.path());
    let other = canon(other.path());
    std::fs::write(other.join("e.txt"), "OLD").unwrap();
    std::os::unix::fs::symlink(&other, cwd.join("link")).unwrap();
    std::os::unix::fs::symlink(other.join("e.txt"), cwd.join("e-link.txt")).unwrap();
    let dirs = vec![cwd.clone()];
    assert!(!within_dirs(Path::new("link/new.txt"), &cwd, &dirs));
    assert!(!within_dirs(Path::new("e-link.txt"), &cwd, &dirs));
    assert_eq!(resolve(Path::new("link/new.txt"), &cwd), Some(other.join("new.txt")));
    let class = classify_tool("edit", &json!({ "path": "e-link.txt" }), &cwd, None, true);
    assert_eq!(class, ToolClass::FileEditOutsideWorkingDirs(other.join("e.txt")));
    assert!(matches!(accept_edits(class), Decision::Prompt { .. }));
}

#[test]
fn accept_edits_matrix_unchanged_for_other_classes() {
    assert_eq!(accept_edits_decision(ToolClass::ReadOnly), Decision::Allow);
    assert_eq!(accept_edits_decision(ToolClass::FsCommandInCwd), Decision::Allow);
    assert!(matches!(accept_edits_decision(ToolClass::Other), Decision::Prompt { .. }));
}

#[test]
fn other_modes_unchanged_for_outside_edit() {
    let class = ToolClass::FileEditOutsideWorkingDirs(PathBuf::from("/elsewhere/x"));
    let run = |mode| decide(mode, PermissionPrompts::User, true, class.clone(), &RuleDecision::Unmatched, false, None, "Write(x)");
    assert_eq!(run(PermissionMode::Auto), Decision::Classifier);
    assert_eq!(run(PermissionMode::BypassPermissions), Decision::Allow);
    assert!(matches!(run(PermissionMode::Manual), Decision::Prompt { .. }));
    assert!(matches!(run(PermissionMode::Plan), Decision::Prompt { .. }));
    assert!(matches!(run(PermissionMode::DontAsk), Decision::Deny { .. }));
}

#[test]
fn decide_readonly_outside_working_dirs_matrix() {
    use std::path::PathBuf;
    use PermissionMode::{AcceptEdits, Auto, Manual, Plan};
    let p = PermissionPrompts::User;
    let outside = ToolClass::ReadOnlyOutsideWorkingDirs(PathBuf::from("/etc/hosts"));

    // default/manual：範圍外唯讀讀取回 Prompt（不再一律放行，D-067）
    assert!(matches!(
        decide(
            Manual,
            p,
            true,
            outside.clone(),
            &RuleDecision::Unmatched,
            false,
            None,
            "Read(/etc/hosts)"
        ),
        Decision::Prompt { .. }
    ));
    // acceptEdits：同樣回 Prompt（D-067）
    assert!(matches!(
        decide(
            AcceptEdits,
            p,
            true,
            outside.clone(),
            &RuleDecision::Unmatched,
            false,
            None,
            "Read(/etc/hosts)"
        ),
        Decision::Prompt { .. }
    ));
    // plan：同樣回 Prompt
    assert!(matches!(
        decide(
            Plan,
            p,
            true,
            outside.clone(),
            &RuleDecision::Unmatched,
            false,
            None,
            "Read(/etc/hosts)"
        ),
        Decision::Prompt { .. }
    ));
    // auto：維持 cwd 外唯讀放行（REQ-289 OQ-5，不受本項影響）
    assert_eq!(
        decide(
            Auto,
            p,
            true,
            outside,
            &RuleDecision::Unmatched,
            false,
            None,
            "Read(/etc/hosts)"
        ),
        Decision::Allow
    );
    // cwd 內唯讀仍直接放行（不受新分支影響）
    assert_eq!(
        decide(
            Manual,
            p,
            true,
            ToolClass::ReadOnly,
            &RuleDecision::Unmatched,
            false,
            None,
            "Read(x)"
        ),
        Decision::Allow
    );
}

#[test]
fn read_inside_cwd_readonly_allowed() {
    let cwd = tmp("ommd-d067-cwd-");
    let cwd = canon(cwd.path());
    let class = classify_tool("read", &json!({ "path": "a.txt" }), &cwd, None, true);
    assert_eq!(class, ToolClass::ReadOnly);
    assert_eq!(accept_edits(class), Decision::Allow);
}

#[test]
fn read_outside_cwd_readonly_outside_prompts() {
    let cwd = tmp("ommd-d067-cwd-");
    let other = tmp("ommd-d067-out-");
    let cwd = canon(cwd.path());
    let target = canon(other.path()).join("secret.txt");
    let class = classify_tool("read", &json!({ "path": target.to_str().unwrap() }), &cwd, None, true);
    assert_eq!(class, ToolClass::ReadOnlyOutsideWorkingDirs(target.clone()));
    let Decision::Prompt { reason } = accept_edits(class) else { panic!("expected Prompt") };
    assert!(reason.contains(target.to_str().unwrap()));
}

#[test]
fn glob_outside_cwd_readonly_outside_prompts() {
    let cwd = tmp("ommd-d067-cwd-");
    let other = tmp("ommd-d067-out-");
    let cwd = canon(cwd.path());
    let target = canon(other.path()).join("*.txt");
    let class = classify_tool("glob", &json!({ "pattern": target.to_str().unwrap() }), &cwd, None, true);
    assert!(matches!(class, ToolClass::ReadOnlyOutsideWorkingDirs(_)));
    assert!(matches!(accept_edits(class), Decision::Prompt { .. }));
}
