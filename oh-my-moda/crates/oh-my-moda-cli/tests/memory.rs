use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn home_fixture() -> tempfile::TempDir {
    tempdir().unwrap()
}

fn write_memory_files(home: &tempfile::TempDir, project: &str) {
    let memory_dir = home
        .path()
        .join(".claude/projects")
        .join(project)
        .join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(
        memory_dir.join("test1.md"),
        "---\nname: test1\ndescription: Test memory 1\nmetadata:\n  type: reference\n---\nContent 1",
    )
    .unwrap();
    fs::write(
        memory_dir.join("test2.md"),
        "---\nname: test2\ndescription: Test memory 2\nmetadata:\n  type: reference\n---\nContent 2",
    )
    .unwrap();
}

#[test]
fn test_memory_list() {
    let home = home_fixture();
    write_memory_files(&home, "my-project");

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("memory")
        .arg("list")
        .arg("--project")
        .arg("my-project");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("- [test1](test1.md) — Test memory 1"))
        .stdout(predicate::str::contains("- [test2](test2.md) — Test memory 2"));
}

#[test]
fn test_memory_read() {
    let home = home_fixture();
    let memory_dir = home
        .path()
        .join(".claude/projects")
        .join("my-project")
        .join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(
        memory_dir.join("test.md"),
        "---\nname: test\ndescription: Test memory\nmetadata:\n  type: reference\n---\nContent",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("memory")
        .arg("read")
        .arg("test")
        .arg("--project")
        .arg("my-project");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Content"));
}

#[test]
fn test_memory_write() {
    let home = home_fixture();
    let memory_dir = home
        .path()
        .join(".claude/projects")
        .join("my-project")
        .join("memory");

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("memory")
        .arg("write")
        .arg("test")
        .arg("--content")
        .arg("New content")
        .arg("--project")
        .arg("my-project");
    cmd.assert().success();

    let content = fs::read_to_string(memory_dir.join("test.md")).unwrap();
    assert!(content.contains("New content"));
    assert!(content.contains("name: test"));
}

#[test]
fn test_memory_delete() {
    let home = home_fixture();
    let memory_dir = home
        .path()
        .join(".claude/projects")
        .join("my-project")
        .join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(
        memory_dir.join("test.md"),
        "---\nname: test\ndescription: Test memory\nmetadata:\n  type: reference\n---\nContent",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("memory")
        .arg("delete")
        .arg("test")
        .arg("--project")
        .arg("my-project");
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
    let home = home_fixture();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("memory")
        .arg("write")
        .arg("Invalid_Name")
        .arg("--content")
        .arg("Content")
        .arg("--project")
        .arg("my-project");
    cmd.assert()
        .success()
        .stderr(predicate::str::contains("Memory name must be kebab-case"));
}

#[test]
fn test_project_slug_encodes_special_characters() {
    // FR-211-03 / AC-211-03: `my project@test` → `my-project-test`.
    let home = home_fixture();
    let expected_slug = "my-project-test";
    let memory_dir = home
        .path()
        .join(".claude/projects")
        .join(expected_slug)
        .join("memory");
    fs::create_dir_all(&memory_dir).unwrap();
    fs::write(
        memory_dir.join("note.md"),
        "---\nname: note\ndescription: A note\nmetadata:\n  type: reference\n---\nContent",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("memory")
        .arg("list")
        .arg("--project")
        .arg("my project@test");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("- [note](note.md) — A note"));
}

#[test]
fn test_project_slug_prevents_path_traversal() {
    // FR-211-04 / NFR-211-02: `../../etc` must be sanitized to `------etc` and
    // kept under ~/.claude/projects, never allowed to traverse the filesystem.
    let home = home_fixture();

    // `../../etc` encodes to `------etc` (each `.`/`/` → `-`).
    let slug = oh_my_moda_cli::memory::project_slug("../../etc");
    assert_eq!(slug, "------etc");
    let slug_dir = home.path().join(".claude/projects").join(&slug).join("memory");
    fs::create_dir_all(&slug_dir).unwrap();
    fs::write(
        slug_dir.join("traversal.md"),
        "---\nname: traversal\ndescription: should not be reached via traversal\nmetadata:\n  type: reference\n---\nContent",
    )
    .unwrap();

    let mut cmd = Command::cargo_bin("ommd").unwrap();
    cmd.env("HOME", home.path())
        .arg("memory")
        .arg("list")
        .arg("--project")
        .arg("../../etc");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("should not be reached via traversal"));

    // The real `etc` directory outside projects must not be created/touched.
    let escaped = home.path().join("etc").join("memory");
    assert!(!escaped.exists());
}
