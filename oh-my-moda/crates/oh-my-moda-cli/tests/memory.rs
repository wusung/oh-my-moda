use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_memory_list() {
    let temp_dir = tempdir().unwrap();
    let memory_dir = temp_dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();

    // Create test memory files
    fs::write(
        memory_dir.join("test1.md"),
        "---\nname: test1\ndescription: Test memory 1\nmetadata:\n  type: reference\n---\nContent 1",
    ).unwrap();
    fs::write(
        memory_dir.join("test2.md"),
        "---\nname: test2\ndescription: Test memory 2\nmetadata:\n  type: reference\n---\nContent 2",
    ).unwrap();

    // Mock get_memory_dir to return temp_dir
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.arg("memory")
        .arg("list")
        .arg("--project")
        .arg(temp_dir.path().to_str().unwrap());
    cmd.assert()
        .success()
        .stdout(predicate::str::contains(
            "- [test1](test1.md) — Test memory 1",
        ))
        .stdout(predicate::str::contains(
            "- [test2](test2.md) — Test memory 2",
        ));
}

#[test]
fn test_memory_read() {
    let temp_dir = tempdir().unwrap();
    let memory_dir = temp_dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();

    fs::write(
        memory_dir.join("test.md"),
        "---\nname: test\ndescription: Test memory\nmetadata:\n  type: reference\n---\nContent",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.arg("memory")
        .arg("read")
        .arg("test")
        .arg("--project")
        .arg(temp_dir.path().to_str().unwrap());
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Content"));
}

#[test]
fn test_memory_write() {
    let temp_dir = tempdir().unwrap();
    let memory_dir = temp_dir.path().join("memory");

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.arg("memory")
        .arg("write")
        .arg("test")
        .arg("--content")
        .arg("New content")
        .arg("--project")
        .arg(temp_dir.path().to_str().unwrap());
    cmd.assert().success();

    let content = fs::read_to_string(memory_dir.join("test.md")).unwrap();
    assert!(content.contains("New content"));
    assert!(content.contains("name: test"));
}

#[test]
fn test_memory_delete() {
    let temp_dir = tempdir().unwrap();
    let memory_dir = temp_dir.path().join("memory");
    fs::create_dir_all(&memory_dir).unwrap();

    fs::write(
        memory_dir.join("test.md"),
        "---\nname: test\ndescription: Test memory\nmetadata:\n  type: reference\n---\nContent",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.arg("memory")
        .arg("delete")
        .arg("test")
        .arg("--project")
        .arg(temp_dir.path().to_str().unwrap());
    cmd.assert().success();

    assert!(!memory_dir.join("test.md").exists());
}

#[test]
fn test_memory_list_without_project_uses_current_dir() {
    let temp_home = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", temp_home.path()).arg("memory").arg("list");
    // Must not panic (exit 101); success implies exit 0.
    cmd.assert().success();
}

#[test]
fn test_memory_list_empty_project_exits_2() {
    let temp_home = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", temp_home.path())
        .arg("memory")
        .arg("list")
        .arg("--project")
        .arg("");
    cmd.assert()
        .code(2)
        .stderr(predicate::str::contains("--project must not be empty"));
}

#[test]
fn test_invalid_memory_name() {
    let temp_dir = tempdir().unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.arg("memory")
        .arg("write")
        .arg("Invalid_Name")
        .arg("--content")
        .arg("Content")
        .arg("--project")
        .arg(temp_dir.path().to_str().unwrap());
    cmd.assert()
        .success()
        .stderr(predicate::str::contains("Memory name must be kebab-case"));
}
