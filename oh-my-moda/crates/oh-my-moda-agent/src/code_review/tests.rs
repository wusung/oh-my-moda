//! Unit tests for `code_review`（REQ-110 / AC-110-01～06）。

use super::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn init_git(dir: &Path) {
    run_git(dir, &["init", "-q", "-b", "main"]);
    run_git(dir, &["config", "user.email", "t@test"]);
    run_git(dir, &["config", "user.name", "t"]);
}

fn run_git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir.to_str().unwrap())
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed in {dir:?}");
}

fn commit_all(dir: &Path, msg: &str) {
    run_git(dir, &["add", "-A"]);
    run_git(dir, &["commit", "-q", "-m", msg]);
}

fn write(dir: &Path, rel: &str, content: &str) {
    let p = dir.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, content).unwrap();
}

#[test]
fn ac_110_01_root_review_md_todo_finding() {
    let dir = tempfile::tempdir().unwrap();
    init_git(dir.path());
    write(dir.path(), "REVIEW.md", "禁止新增 TODO\n");
    write(dir.path(), "app.go", "package main\n");
    commit_all(dir.path(), "init");
    // 變更引入 TODO（未提交，經 git diff HEAD 退回路徑偵測）。
    write(dir.path(), "app.go", "package main\n// TODO: remove me\nfunc main() {}\n");
    let report = run_code_review(Some(dir.path()));
    assert!(report.contains("禁止新增 TODO"), "report:\n{report}");
    assert!(report.contains("TODO"), "report:\n{report}");
    assert!(!report.contains("wasn't followed"), "report:\n{report}");
}

#[test]
fn ac_110_02_folder_review_md_scoped_to_folder() {
    let dir = tempfile::tempdir().unwrap();
    init_git(dir.path());
    write(dir.path(), "REVIEW.md", "全域規則：不留除錯程式碼\n");
    write(dir.path(), "pkg/a/REVIEW.md", "函式需有 doc comment\n");
    write(dir.path(), "pkg/a/x.go", "package a\nfunc foo() {}\n");
    write(dir.path(), "pkg/b/y.go", "package b\nfunc bar() {}\n");
    commit_all(dir.path(), "init");
    // 只有 pkg/a/x.go 變更；pkg/a/REVIEW.md 必須套用，pkg/b/y.go 不得觸發。
    write(dir.path(), "pkg/a/x.go", "package a\nfunc foo() {}\nfunc baz() {}\n");
    let report = run_code_review(Some(dir.path()));
    assert!(report.contains("pkg/a/REVIEW.md"), "report:\n{report}");
    assert!(report.contains("doc comment"), "report:\n{report}");
    assert!(report.contains("pkg/a/x.go"), "report:\n{report}");
    assert!(!report.contains("pkg/b/y.go"), "report:\n{report}");
}

#[test]
fn ac_110_03_bracket_folder_review_md_applied() {
    let dir = tempfile::tempdir().unwrap();
    init_git(dir.path());
    write(dir.path(), "pkg/(legacy)/[v1]/REVIEW.md", "legacy folder rule\n");
    write(dir.path(), "pkg/(legacy)/[v1]/z.go", "package x\nfunc z() {}\n");
    commit_all(dir.path(), "init");
    write(dir.path(), "pkg/(legacy)/[v1]/z.go", "package x\n// note\nfunc z() {}\n");
    let report = run_code_review(Some(dir.path()));
    assert!(report.contains("pkg/(legacy)/[v1]/REVIEW.md"), "report:\n{report}");
    assert!(report.contains("已套用"), "report:\n{report}");
}

#[test]
fn ac_110_04_oversize_review_md_not_silently_skipped() {
    let dir = tempfile::tempdir().unwrap();
    init_git(dir.path());
    let big = "x".repeat(150_100);
    write(dir.path(), "REVIEW.md", &big);
    write(dir.path(), "app.go", "package main\n");
    commit_all(dir.path(), "init");
    write(dir.path(), "app.go", "package main\nfunc main() {}\n");
    let report = run_code_review(Some(dir.path()));
    assert!(report.contains("150000"), "report:\n{report}");
    assert!(report.contains("截斷"), "report:\n{report}");
    assert!(!report.contains("已完整遵守"), "report:\n{report}");
    // 偵錯日誌應記錄大小與未套用。
    assert!(report.contains("150100 bytes"), "report:\n{report}");
    assert!(report.contains("未套用"), "report:\n{report}");
}

#[test]
fn ac_110_05_no_wasnt_followed_when_no_applicable_review() {
    let dir = tempfile::tempdir().unwrap();
    init_git(dir.path());
    write(dir.path(), "untouched/REVIEW.md", "只在未觸及的資料夾\n");
    write(dir.path(), "app.go", "package main\n");
    commit_all(dir.path(), "init");
    write(dir.path(), "app.go", "package main\nfunc main() {}\n");
    let report = run_code_review(Some(dir.path()));
    assert!(!report.contains("wasn't followed"), "report:\n{report}");
    assert!(report.contains("無適用規則檔"), "report:\n{report}");
}

#[test]
fn ac_110_06_debug_log_records_each_review_md() {
    let dir = tempfile::tempdir().unwrap();
    init_git(dir.path());
    write(dir.path(), "REVIEW.md", "禁止新增 TODO\n");
    write(dir.path(), "pkg/a/REVIEW.md", "函式需有 doc comment\n");
    write(dir.path(), "pkg/a/x.go", "package a\nfunc foo() {}\n");
    commit_all(dir.path(), "init");
    write(dir.path(), "pkg/a/x.go", "package a\n// note\nfunc foo() {}\n");
    let report = run_code_review(Some(dir.path()));
    assert!(report.contains("=== 偵錯日誌（NFR-110-03）==="), "report:\n{report}");
    assert!(report.contains("REVIEW.md"), "report:\n{report}");
    assert!(report.contains("pkg/a/REVIEW.md"), "report:\n{report}");
    assert!(report.contains("已套用"), "report:\n{report}");
    assert!(report.contains("個檔案"), "report:\n{report}");
    // 路徑、大小、適用檔案數、是否套用皆應可見。
    assert!(report.contains("bytes"), "report:\n{report}");
}

#[test]
fn nfr_110_04_no_review_md_keeps_existing_behavior() {
    let dir = tempfile::tempdir().unwrap();
    init_git(dir.path());
    write(dir.path(), "app.go", "package main\nfunc main() {}\n");
    commit_all(dir.path(), "init");
    write(dir.path(), "app.go", "package main\nfunc main() {}\n");
    let report = run_code_review(Some(dir.path()));
    assert!(report.contains("無適用規則檔"), "report:\n{report}");
    assert!(!report.contains("錯誤："), "report:\n{report}");
}

#[test]
fn detect_rules_recognizes_known_rules() {
    assert!(detect_rules("禁止新增 TODO").iter().any(|r| r == "禁止新增 TODO"));
    assert!(detect_rules("no TODO must not appear").iter().any(|r| r == "禁止新增 TODO"));
    assert!(detect_rules("函式需有 doc comment").iter().any(|r| r == "函式需有 doc comment"));
    assert!(detect_rules("require doc comment for functions")
        .iter()
        .any(|r| r == "函式需有 doc comment"));
    assert!(det_rules_empty("無特別規則"));
}

fn det_rules_empty(content: &str) -> bool {
    detect_rules(content).is_empty()
}

#[test]
fn folder_candidates_walks_up_to_root() {
    let changed = vec!["pkg/a/x.go".to_string(), "pkg/b/y.go".to_string()];
    let dirs = folder_candidates(&changed);
    assert_eq!(dirs, vec![PathBuf::from("pkg"), PathBuf::from("pkg/a"), PathBuf::from("pkg/b")]);
}

#[test]
fn is_under_matches_folder_prefix() {
    assert!(is_under("pkg/a/x.go", Path::new("pkg/a")));
    assert!(!is_under("pkg/b/y.go", Path::new("pkg/a")));
    assert!(!is_under("x.go", Path::new("pkg/a")));
}
