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

/// `ommd purge` with an isolated HOME. Refuses to run unless HOME is a temp dir:
/// purge deletes user data, so it must never see the real one.
fn purge_cmd(home: &Path) -> Command {
    let home = home.canonicalize().unwrap();
    let tmp = std::env::temp_dir().canonicalize().unwrap();
    assert!(home.starts_with(&tmp) && home != tmp, "HOME must be a temp dir: {}", home.display());
    let mut cmd = Command::cargo_bin("ommd").unwrap();
    // An inherited OMMD_SESSIONS_DIR would point purge at the developer's real sessions.
    // HOME 與所有資料目錄必須在暫存目錄內，絕不能碰到開發者的真實資料。
    let tmp = std::env::temp_dir().canonicalize().unwrap();
    assert!(home.starts_with(&tmp) && home != tmp, "HOME must be a temp dir: {}", home.display());
    assert!(
        home.join(".moda/sessions").starts_with(&tmp),
        "sessions dir must be under temp: {}",
        home.display()
    );
    cmd.env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("OMMD_SESSIONS_DIR", home.join(".moda/sessions"))
        .env("OMMD_TMPDIR", "/dev/null")
        .env("HOME", home)
        .arg("purge");
    cmd
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

/// Rewrite `~/.claude.json` with unrelated top-level keys and another project's
/// entry next to the entry for `abs`. Returns the full document.
fn add_unrelated_content(claude_json: &Path, abs: &Path) -> Value {
    let mut data = serde_json::json!({
        "numStartups": 42,
        "mcpServers": {"fs": {"command": "npx", "args": ["-y", "server"], "env": {"K": "v"}}},
        "bigId": 18446744073709551615u64,
        "lastCost": 0.12345678901234568,
        "nothing": null,
        "projects": {"/some/other/project": {"allowedTools": ["Bash"], "lastCost": 1.5}}
    });
    data["projects"][abs.to_str().unwrap()] = serde_json::json!({"allowedTools": []});
    fs::write(claude_json, serde_json::to_string_pretty(&data).unwrap()).unwrap();
    data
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

    let mut cmd = purge_cmd(home.path());
    cmd.arg(abs.to_str().unwrap())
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

    let mut cmd = purge_cmd(home.path());
    cmd.arg(abs.to_str().unwrap())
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
    let mut cmd = purge_cmd(home.path());
    cmd.arg("--all")
        .arg("--dry-run");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains(abs1.to_str().unwrap()))
        .stdout(predicate::str::contains(abs2.to_str().unwrap()));

    // --all -y removes all entries from ~/.claude.json.
    let mut cmd = purge_cmd(home.path());
    cmd.arg("--all")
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

    let mut cmd = purge_cmd(home.path());
    cmd.arg(abs.to_str().unwrap())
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
    let mut cmd = purge_cmd(home.path());
    cmd.arg("/nonexistent")
        .arg("-y");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("No ommd project data found for /nonexistent under"));

    // --all <path> -y → mutual exclusion error.
    let mut cmd = purge_cmd(home.path());
    cmd.arg("--all")
        .arg("/some/path")
        .arg("-y");
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("mutually exclusive"));
}

// D-165 #6: only the purged project's entry goes; everything else is kept.
#[test]
fn d165_purge_path_keeps_other_keys_and_projects() {
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, claude_json) = setup_test(&home, &project_dir);
    let mut expected = add_unrelated_content(&claude_json, &abs);
    expected["projects"].as_object_mut().unwrap().remove(abs.to_str().unwrap());

    purge_cmd(home.path()).arg(&abs).arg("-y").assert().success();

    assert_eq!(read_json(&claude_json), expected);
}

// D-165 #6: --all empties `projects` and keeps every other top-level key.
#[test]
fn d165_purge_all_keeps_other_keys() {
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, claude_json) = setup_test(&home, &project_dir);
    let mut expected = add_unrelated_content(&claude_json, &abs);
    expected["projects"] = serde_json::json!({});

    purge_cmd(home.path()).args(["--all", "-y"]).assert().success();

    assert_eq!(read_json(&claude_json), expected);
}

// D-165: an entry keyed by a symlink to the project is removed as well.
#[cfg(unix)]
#[test]
fn d165_entries_keyed_by_symlink_are_removed() {
    for all in [false, true] {
        let home = tempdir().unwrap();
        let project_dir = tempdir().unwrap();
        let (_, claude_json) = setup_test(&home, &project_dir);
        let link = home.path().join("link-to-project");
        std::os::unix::fs::symlink(project_dir.path(), &link).unwrap();
        let mut data = serde_json::json!({"numStartups": 1, "projects": {}});
        data["projects"][link.to_str().unwrap()] = serde_json::json!({});
        fs::write(&claude_json, data.to_string()).unwrap();

        let mut cmd = purge_cmd(home.path());
        if all { cmd.arg("--all") } else { cmd.arg(&link) };
        cmd.arg("-y").assert().success();

        assert_eq!(read_json(&claude_json), serde_json::json!({"numStartups": 1, "projects": {}}), "all={all}");
    }
}

// D-165 #7: the user's own directories in the project root are never touched or listed.
#[test]
fn d165_project_root_directories_are_kept_and_not_listed() {
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, _) = setup_test(&home, &project_dir);
    let files: Vec<PathBuf> = ["tasks", "transcripts", "file-history"]
        .iter()
        .map(|dir| {
            fs::create_dir(abs.join(dir)).unwrap();
            let file = abs.join(dir).join("mine.md");
            fs::write(&file, "mine").unwrap();
            file
        })
        .collect();

    let listed_in_root = |out: &[u8]| {
        let out = String::from_utf8_lossy(out).into_owned();
        files.iter().any(|f| out.contains(f.parent().unwrap().to_str().unwrap()))
    };

    let out = purge_cmd(home.path()).arg(&abs).arg("--dry-run").output().unwrap();
    assert!(out.status.success());
    assert!(!listed_in_root(&out.stdout), "dry-run lists project root data");

    // -i with every answer "n": prompts must not offer them either.
    let out = purge_cmd(home.path()).arg(&abs).arg("-i").write_stdin("n\n".repeat(10)).output().unwrap();
    assert!(!listed_in_root(&out.stdout), "-i offers project root data");

    purge_cmd(home.path()).arg(&abs).arg("-y").assert().success();
    for file in &files {
        assert_eq!(fs::read_to_string(file).unwrap(), "mine", "{}", file.display());
    }
}

// D-165 #8: an unusable ~/.claude.json stops purge before anything is deleted.
#[test]
fn d165_invalid_claude_json_aborts_before_deleting() {
    let bad: [(&[u8], &str); 7] = [
        (b"{ bad", "not valid JSON"),
        (b"{\"projects\": {", "not valid JSON"),
        (b"", "not valid JSON"),
        (b"\xff\xfe", "not valid JSON"),
        (b"[]", "not a JSON object"),
        (b"{\"projects\":[]}", "\"projects\""),
        (b"{\"projects\": null}", "\"projects\""),
    ];
    for (content, reason) in bad {
        for mode in ["-y", "--dry-run"] {
            for all in [false, true] {
                let home = tempdir().unwrap();
                let project_dir = tempdir().unwrap();
                let (abs, claude_json) = setup_test(&home, &project_dir);
                fs::write(&claude_json, content).unwrap();

                let mut cmd = purge_cmd(home.path());
                if all { cmd.arg("--all") } else { cmd.arg(&abs) };
                let case = format!("{:?} {mode} all={all}", String::from_utf8_lossy(content));
                let out = cmd.arg(mode).output().unwrap();

                assert!(!out.status.success(), "must fail: {case}");
                let stderr = String::from_utf8_lossy(&out.stderr);
                let path = home.path().canonicalize().unwrap().join(".claude.json");
                assert!(stderr.contains(path.to_str().unwrap()) && stderr.contains(reason), "{case}: {stderr}");
                assert_eq!(fs::read(&claude_json).unwrap(), content, "{case}");
                let base = home.path().join(".claude/projects").join(project_key_for(&abs));
                for dir in ["transcripts", "tasks", "file-history"] {
                    assert!(base.join(dir).exists(), "{dir} deleted: {case}");
                }
            }
        }
    }
}

// D-165: without ~/.claude.json, data directories are still purged.
#[test]
fn d165_missing_claude_json_is_not_an_error() {
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, claude_json) = setup_test(&home, &project_dir);
    fs::remove_file(&claude_json).unwrap();

    purge_cmd(home.path()).arg(&abs).arg("-y").assert().success();

    assert!(!home.path().join(".claude/projects").join(project_key_for(&abs)).join("tasks").exists());
    assert!(!claude_json.exists());
}

/// The summary line naming the backup at `~/<name>` (FR-069-11).
fn backup_line(home: &Path, name: &str) -> String {
    let path = home.canonicalize().unwrap().join(name);
    format!("Backup of ~/.claude.json: {} (still contains the removed project entries)\n", path.display())
}

// D-165: the backup line appears for --all, and only when a backup was made.
#[test]
fn d165_summary_names_backup_only_when_made() {
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, _) = setup_test(&home, &project_dir);
    purge_cmd(home.path())
        .args(["--all", "-y"])
        .assert()
        .success()
        .stdout(predicate::str::contains(backup_line(home.path(), ".claude.json.purge.bak")));

    let tasks = home.path().join(".claude/projects").join(project_key_for(&abs)).join("tasks");
    fs::create_dir_all(tasks).unwrap();
    purge_cmd(home.path())
        .arg(&abs)
        .arg("-y")
        .assert()
        .success()
        .stdout(predicate::str::contains("1/1 item(s) deleted").and(predicate::str::contains("Backup").not()));
}

// D-165 #9: a second purge right after the first keeps the first backup.
#[test]
fn d165_second_purge_keeps_first_backup() {
    let home = tempdir().unwrap();
    let (dir1, dir2) = (tempdir().unwrap(), tempdir().unwrap());
    let (abs1, claude_json) = setup_test(&home, &dir1);
    let (abs2, _) = setup_test(&home, &dir2);
    let original = fs::read(&claude_json).unwrap();

    let line = |name| predicate::str::contains(backup_line(home.path(), name));
    purge_cmd(home.path()).arg(&abs1).arg("-y").assert().success().stdout(line(".claude.json.purge.bak"));
    let after_first = fs::read(&claude_json).unwrap();
    purge_cmd(home.path()).arg(&abs2).arg("-y").assert().success().stdout(line(".claude.json.purge.bak.1"));

    assert_eq!(fs::read(home.path().join(".claude.json.purge.bak")).unwrap(), original);
    assert_eq!(fs::read(home.path().join(".claude.json.purge.bak.1")).unwrap(), after_first);
}

// D-165 #9: a symlinked ~/.claude.json stays a link, its target is updated, 0600 is kept.
#[cfg(unix)]
#[test]
fn d165_symlink_and_mode_are_preserved() {
    use std::os::unix::fs::PermissionsExt;
    let home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    let (abs, claude_json) = setup_test(&home, &project_dir);
    let mut expected = add_unrelated_content(&claude_json, &abs);
    expected["projects"].as_object_mut().unwrap().remove(abs.to_str().unwrap());
    let dotfiles = home.path().join("dotfiles");
    fs::create_dir(&dotfiles).unwrap();
    let target = dotfiles.join("claude.json");
    fs::rename(&claude_json, &target).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
    std::os::unix::fs::symlink("dotfiles/claude.json", &claude_json).unwrap();

    purge_cmd(home.path()).arg(&abs).arg("-y").assert().success();

    assert_eq!(fs::read_link(&claude_json).unwrap(), Path::new("dotfiles/claude.json"));
    assert_eq!(read_json(&target), expected);
    let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&target), 0o600);
    assert_eq!(mode(&home.path().join(".claude.json.purge.bak")), 0o600);
    assert_eq!(fs::read_dir(&dotfiles).unwrap().count(), 1, "temporary file left behind");
}
