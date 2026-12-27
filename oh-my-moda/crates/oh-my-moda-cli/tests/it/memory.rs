use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;
use crate::memory;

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
    // D-055: write errors exit non-zero with the reason on stderr.
    cmd.assert()
        .failure()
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

// ---- D-055: write updates the MEMORY.md index in CC format ----

fn memory_dir_of(home: &tempfile::TempDir, project: &str) -> std::path::PathBuf {
    home.path().join(".claude/projects").join(project).join("memory")
}

fn ommd_memory(home: &tempfile::TempDir, args: &[&str]) -> assert_cmd::assert::Assert {
    Command::cargo_bin("ommd")
        .unwrap()
        .env("HOME", home.path())
        .arg("memory")
        .args(args)
        .args(["--project", "my-project"])
        .assert()
}

#[test]
fn d055_write_without_frontmatter_indexes_name() {
    let home = home_fixture();
    ommd_memory(&home, &["write", "marker", "--content", "plain note"]).success();
    let index = fs::read_to_string(memory_dir_of(&home, "my-project").join("MEMORY.md")).unwrap();
    assert_eq!(index, "- [marker](marker.md) — marker\n");
    ommd_memory(&home, &["list"])
        .success()
        .stdout(predicate::str::contains("- [marker](marker.md) — marker"));
}

#[test]
fn d055_write_with_frontmatter_uses_description() {
    let home = home_fixture();
    let content = "---\nname: fm\ndescription: Frontmatter summary\nmetadata:\n  type: user\n---\nBody";
    ommd_memory(&home, &["write", "fm", &format!("--content={content}")]).success();
    let dir = memory_dir_of(&home, "my-project");
    let index = fs::read_to_string(dir.join("MEMORY.md")).unwrap();
    assert_eq!(index, "- [fm](fm.md) — Frontmatter summary\n");
    // Content with its own frontmatter is stored verbatim (no second block).
    let file = fs::read_to_string(dir.join("fm.md")).unwrap();
    assert_eq!(file.matches("description:").count(), 1);
}

#[test]
fn d055_write_same_name_twice_keeps_one_index_line() {
    let home = home_fixture();
    let dir = memory_dir_of(&home, "my-project");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("MEMORY.md"), "- [other](other.md) — kept by hand\n").unwrap();
    ommd_memory(&home, &["write", "dup", "--content", "one"]).success();
    let second = "---\nname: dup\ndescription: Second\nmetadata:\n  type: user\n---\ntwo";
    ommd_memory(&home, &["write", "dup", &format!("--content={second}")]).success();
    let index = fs::read_to_string(dir.join("MEMORY.md")).unwrap();
    assert_eq!(index.matches("(dup.md)").count(), 1, "{index}");
    assert!(index.contains("- [dup](dup.md) — Second"), "{index}");
    assert!(index.contains("- [other](other.md) — kept by hand"), "{index}");
}

#[test]
fn d055_read_missing_exits_nonzero() {
    let home = home_fixture();
    ommd_memory(&home, &["read", "nope"])
        .failure()
        .stderr(predicate::str::contains("Memory file not found: nope"));
}

#[test]
fn d055_ac_211_01_write_then_list_black_box() {
    // AC-211-01: `ommd --project my-project memory write …` then
    // `ommd --project my-project memory list` shows the entry.
    let home = home_fixture();
    let run = |args: &[&str]| {
        Command::cargo_bin("ommd")
            .unwrap()
            .env("HOME", home.path())
            .args(["--project", "my-project", "memory"])
            .args(args)
            .assert()
    };
    run(&["write", "--content", "AC-211-01 note", "marker"])
        .success()
        .stdout(predicate::str::contains("Memory file updated: marker"));
    run(&["list"])
        .success()
        .stdout(predicate::str::contains("- [marker](marker.md) — marker"));
    assert!(memory_dir_of(&home, "my-project").join("marker.md").exists());
}
