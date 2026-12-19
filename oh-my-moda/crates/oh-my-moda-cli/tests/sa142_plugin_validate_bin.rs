//! SA-142 / REQ-133：`ommd plugin validate` 對 `bin/` 內含檔案的外掛發出 warning，`--strict` 時失敗。

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use std::path::Path;

const WARN: &str = "bin/ directory contains files";

fn make_plugin(root: &Path) {
    fs::write(
        root.join("SKILL.md"),
        "---\nname: demo\ndescription: demo plugin\n---\nbody",
    )
    .unwrap();
    fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    fs::write(root.join(".claude-plugin/plugin.json"), r#"{"name":"demo"}"#).unwrap();
}

/// bin/tool 被執行時會寫出 marker 檔（AC-133-05 用的副作用腳本）。
fn add_bin_tool(root: &Path, marker: &Path) {
    fs::create_dir_all(root.join("bin")).unwrap();
    let tool = root.join("bin/tool");
    fs::write(&tool, format!("#!/bin/sh\ntouch '{}'\n", marker.display())).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn validate(root: &Path, strict: bool) -> assert_cmd::assert::Assert {
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.args(["plugin", "validate"]).arg(root);
    if strict {
        cmd.arg("--strict");
    }
    cmd.assert()
}

/// AC-133-01 + AC-133-05：有 bin/ 檔案 → warning、退出碼 0、bin/tool 未被執行。
#[test]
fn bin_files_warn_without_strict_exit_zero() {
    let tmp = tempfile::tempdir().unwrap();
    let marker = tmp.path().join("executed.marker");
    let plugin = tmp.path().join("plugin");
    fs::create_dir_all(&plugin).unwrap();
    make_plugin(&plugin);
    add_bin_tool(&plugin, &marker);
    validate(&plugin, false)
        .success()
        .stderr(predicate::str::contains(format!("warning: demo: {WARN}")))
        .stderr(predicate::str::contains("claude.ai rejects plugins with bin/ contents"));
    assert!(!marker.exists(), "bin/tool must not be executed");
}

/// AC-133-02：同一 fixture 加 --strict → 非零退出碼，輸出指明該 warning。
#[test]
fn bin_files_with_strict_fail() {
    let tmp = tempfile::tempdir().unwrap();
    let marker = tmp.path().join("executed.marker");
    let plugin = tmp.path().join("plugin");
    fs::create_dir_all(&plugin).unwrap();
    make_plugin(&plugin);
    add_bin_tool(&plugin, &marker);
    validate(&plugin, true)
        .failure()
        .stderr(predicate::str::contains(WARN))
        .stderr(predicate::str::contains("PLG_VALIDATE_STRICT"));
    assert!(!marker.exists(), "bin/tool must not be executed");
}

/// AC-133-03：無 bin/ → 無 warning，--strict 仍成功。
#[test]
fn no_bin_dir_no_warning_even_strict() {
    let tmp = tempfile::tempdir().unwrap();
    make_plugin(tmp.path());
    validate(tmp.path(), true)
        .success()
        .stderr(predicate::str::contains(WARN).not());
}

/// AC-133-04：bin/ 為空目錄 → 無 warning，--strict 仍成功。
#[test]
fn empty_bin_dir_no_warning_even_strict() {
    let tmp = tempfile::tempdir().unwrap();
    make_plugin(tmp.path());
    fs::create_dir_all(tmp.path().join("bin")).unwrap();
    validate(tmp.path(), true)
        .success()
        .stderr(predicate::str::contains(WARN).not());
}

/// Lead 裁決：符號連結視為檔案（不跟隨）。
#[cfg(unix)]
#[test]
fn symlink_in_bin_counts_as_file() {
    let tmp = tempfile::tempdir().unwrap();
    make_plugin(tmp.path());
    fs::create_dir_all(tmp.path().join("bin")).unwrap();
    std::os::unix::fs::symlink("/nonexistent/target", tmp.path().join("bin/link")).unwrap();
    validate(tmp.path(), false)
        .success()
        .stderr(predicate::str::contains(WARN));
}
