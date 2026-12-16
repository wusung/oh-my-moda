//! Integration tests for `ommd purge` (REQ-069, AC-069-01~05).
//!
//! Runs the real `ommd purge` binary via `cargo test` (the permitted local path;
//! `cargo run` is blocked locally by cargo-gate).

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

fn project_key_for(path: &Path) -> String {
    path.to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect()
}

/// Create a test project with data directories and a ~/.claude.json entry.
/// Merges into existing ~/.claude.json so multiple projects can co-exist.
/// Returns (canonical project path, path to ~/.claude.json).
fn setup_test(home: &tempfile::TempDir, project_dir: &tempfile::TempDir) -> (PathBuf, PathBuf) {
    let abs = project_dir.path().canonicalize().unwrap();
    let key = project_key_for(&abs);

    // Create data directories under ~/.claude/projects/<key>/
    let base = home.path().join(".claude/projects").join(&key);
    fs::create_dir_all(base.join("transcripts")).unwrap();
    fs::create_dir_all(base.join("tasks")).unwrap();
    fs::create_dir_all(base.join("file-history")).unwrap();

    // Merge into existing ~/.claude.json.
    let claude_json = home.path().join(".claude.json");
    let mut data: serde_json::Value = fs::read_to_string(&claude_json)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({"projects": {}}));
    let obj = data.as_object_mut().unwrap();
    let projects = obj.entry("projects").or_insert_with(|| Value::Object(Map::new()));
    let projects_map = projects.as_object_mut().unwrap();
    projects_map.insert(abs.to_string_lossy().into(), Value::Object(Map::new()));
    fs::write(&claude_json, serde_json::to_string(&data).unwrap()).unwrap();

    (abs, claude_json)
}

// AC-069-01: --dry-run lists items; ~/.claude.json unchanged byte-for-byte.
#[test]
fn ac_069_01_dry_run_lists_items_and_claude_json_unchanged() {
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, claude_json) = setup_test(&home, &project_dir);

    let original = fs::read_to_string(&claude_json).unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("purge")
        .arg(abs.to_str().unwrap())
        .arg("--dry-run");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("transcripts"))
        .stdout(predicate::str::contains("tasks"))
        .stdout(predicate::str::contains("file-history"))
        .stdout(predicate::str::contains("~/.claude.json entry"));

    let after = fs::read_to_string(&claude_json).unwrap();
    assert_eq!(original, after, "~/.claude.json must be unchanged by --dry-run");
}

// AC-069-02: -y deletes data directories and removes ~/.claude.json entry.
#[test]
fn ac_069_02_purge_y_deletes_data_and_claude_entry() {
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, claude_json) = setup_test(&home, &project_dir);
    let key = project_key_for(&abs);
    let base = home.path().join(".claude/projects").join(&key);

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("purge")
        .arg(abs.to_str().unwrap())
        .arg("-y");
    cmd.assert().success();

    assert!(!base.join("transcripts").exists(), "transcripts should be deleted");
    assert!(!base.join("tasks").exists(), "tasks should be deleted");
    assert!(!base.join("file-history").exists(), "file-history should be deleted");

    let content = fs::read_to_string(&claude_json).unwrap();
    let json: Value = serde_json::from_str(&content).unwrap();
    let projects = json["projects"].as_object().unwrap();
    assert!(
        !projects.contains_key(abs.to_str().unwrap()),
        "project entry should be removed from ~/.claude.json"
    );
}

// AC-069-03: --all --dry-run lists all; --all -y removes all entries.
#[test]
fn ac_069_03_all_dry_run_and_all_y() {
    let home = tempdir().unwrap();
    let project_dir1 = tempdir().unwrap();
    let project_dir2 = tempdir().unwrap();

    let (abs1, _) = setup_test(&home, &project_dir1);
    let (abs2, _) = setup_test(&home, &project_dir2);

    // --all --dry-run lists all projects.
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("purge")
        .arg("--all")
        .arg("--dry-run");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains(abs1.to_str().unwrap()))
        .stdout(predicate::str::contains(abs2.to_str().unwrap()));

    // --all -y removes all entries from ~/.claude.json.
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("purge")
        .arg("--all")
        .arg("-y");
    cmd.assert().success();

    let content = fs::read_to_string(home.path().join(".claude.json")).unwrap();
    let json: Value = serde_json::from_str(&content).unwrap();
    let projects = json["projects"].as_object().unwrap();
    assert!(!projects.contains_key(abs1.to_str().unwrap()));
    assert!(!projects.contains_key(abs2.to_str().unwrap()));
}

// AC-069-04: non-interactive (stdin not TTY) without -y/--dry-run → exit non-zero, no deletion.
#[test]
fn ac_069_04_non_interactive_without_y_refuses() {
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, _) = setup_test(&home, &project_dir);
    let key = project_key_for(&abs);
    let base = home.path().join(".claude/projects").join(&key);

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("purge")
        .arg(abs.to_str().unwrap())
        .pipe_stdin("/dev/null")
        .unwrap();
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("non-interactive"));

    // No deletion occurred.
    assert!(base.join("transcripts").exists(), "transcripts should not be deleted");
    assert!(base.join("tasks").exists(), "tasks should not be deleted");
    assert!(base.join("file-history").exists(), "file-history should not be deleted");
}

// AC-069-05: /nonexistent -y → error; --all <path> -y → mutual exclusion error.
#[test]
fn ac_069_05_nonexistent_path_and_mutual_exclusion() {
    let home = tempdir().unwrap();

    // /nonexistent -y → non-zero exit with clear error.
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("purge")
        .arg("/nonexistent")
        .arg("-y");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("does not exist"));

    // --all <path> -y → mutual exclusion error.
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("purge")
        .arg("--all")
        .arg("/some/path")
        .arg("-y");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("mutually exclusive"));
}
