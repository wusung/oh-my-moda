//! AC-294-12 與 K6。
use crate::session::retention::{sweep, SweepStats};
use oh_my_moda_agent::tool::output_limit::store::{SUBAGENTS_DIR_NAME, ToolResults};
use serde_json::json;
use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAY: Duration = Duration::from_secs(86_400);
const AGENT_FILE: &str = "agent-00000000-0000-4000-8000-000000000000.jsonl";

fn save(sessions: &Path, id: &str) -> PathBuf {
    ToolResults::for_session(sessions, id).save("bash", |f| f.write_all(b"x")).unwrap()
}

fn save_subagent(sessions: &Path, id: &str) -> PathBuf {
    let dir = sessions.join(id).join(SUBAGENTS_DIR_NAME);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(AGENT_FILE);
    fs::write(&path, "x").unwrap();
    path
}

fn record(sessions: &Path, id: &str, days_ago: u32) {
    let used = (SystemTime::now() - DAY * days_ago).duration_since(UNIX_EPOCH).unwrap().as_secs();
    fs::write(sessions.join(format!("{id}.json")), json!({"id": id, "created_unix": used, "last_used_unix": used}).to_string()).unwrap();
}

fn run(sessions: &Path, now: SystemTime) -> SweepStats {
    sweep(sessions, None, None, 30, now)
}

#[test]
fn removed_with_the_expired_session_only() {
    let tmp = tempfile::tempdir().unwrap();
    let (old, fresh) = (save(tmp.path(), "old"), save(tmp.path(), "fresh"));
    record(tmp.path(), "old", 40);
    record(tmp.path(), "fresh", 10);
    let stats = run(tmp.path(), SystemTime::now());
    assert!(!old.exists() && !tmp.path().join("old").exists());
    assert!(fresh.exists() && tmp.path().join("fresh.json").exists());
    assert_eq!((stats.deleted, stats.errors), (2, 0));
}

#[test]
fn orphans_follow_their_modification_time() {
    let tmp = tempfile::tempdir().unwrap();
    let path = save(tmp.path(), "orphan");
    fs::create_dir(tmp.path().join("unrelated")).unwrap();
    run(tmp.path(), SystemTime::now() + DAY * 29);
    assert!(path.exists());
    run(tmp.path(), SystemTime::now() + DAY * 31);
    assert!(!tmp.path().join("orphan").exists());
    assert!(tmp.path().join("unrelated").exists());
}

/// 無法解析的紀錄不刪，存檔也保留。
#[test]
fn kept_while_the_record_is_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let path = save(tmp.path(), "bad");
    fs::write(tmp.path().join("bad.json"), "not json").unwrap();
    run(tmp.path(), SystemTime::now() + DAY * 365);
    assert!(path.exists());
}

#[test]
fn links_are_not_followed() {
    for linked in ["old", "old/tool-results"] {
        let tmp = tempfile::tempdir().unwrap();
        let (sessions, out) = (tmp.path().join("sessions"), tmp.path().join("out"));
        fs::create_dir(&sessions).unwrap();
        let outside = save(&out, "s");
        let link = sessions.join(linked);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        let target = if linked == "old" { out.join("s") } else { out.join("s/tool-results") };
        symlink(target, &link).unwrap();
        record(&sessions, "old", 40);
        run(&sessions, SystemTime::now());
        assert!(outside.exists(), "{linked}");
        assert!(!sessions.join("old.json").exists());
    }
}

#[test]
fn unknown_files_are_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let path = save(tmp.path(), "old");
    let unknown = [tmp.path().join("old/notes.md"), path.with_file_name("notes.md")];
    for file in &unknown {
        fs::write(file, "mine").unwrap();
    }
    record(tmp.path(), "old", 40);
    run(tmp.path(), SystemTime::now());
    assert!(!path.exists());
    assert!(unknown.iter().all(|f| f.exists()));
}

/// 過期會話的 `tool-results` 與 `subagents` 一起刪除。
#[test]
fn expired_session_removes_tool_results_and_subagents() {
    let tmp = tempfile::tempdir().unwrap();
    let old_path = save(tmp.path(), "old");
    let old_sub = save_subagent(tmp.path(), "old");
    record(tmp.path(), "old", 40);
    let stats = run(tmp.path(), SystemTime::now());
    assert!(!old_path.exists());
    assert!(!old_sub.exists());
    assert!(!tmp.path().join("old").exists());
    assert_eq!(stats.deleted, 2);
}

/// 未過期的會話：`tool-results` 與 `subagents` 都保留。
#[test]
fn unexpired_session_keeps_tool_results_and_subagents() {
    let tmp = tempfile::tempdir().unwrap();
    let fresh_path = save(tmp.path(), "fresh");
    let fresh_sub = save_subagent(tmp.path(), "fresh");
    record(tmp.path(), "fresh", 10);
    let stats = run(tmp.path(), SystemTime::now());
    assert!(fresh_path.exists());
    assert!(fresh_sub.exists());
    assert_eq!(stats.deleted, 0);
}

/// 只有 `subagents` 有資料，過期時也刪除；未過期時保留。
#[test]
fn subagents_only_follows_expiry() {
    let tmp = tempfile::tempdir().unwrap();
    let sub = save_subagent(tmp.path(), "orphan");
    record(tmp.path(), "orphan", 40);
    run(tmp.path(), SystemTime::now());
    assert!(!sub.exists());
    assert!(!tmp.path().join("orphan").exists());

    let tmp2 = tempfile::tempdir().unwrap();
    let sub2 = save_subagent(tmp2.path(), "kept");
    record(tmp2.path(), "kept", 10);
    run(tmp2.path(), SystemTime::now());
    assert!(sub2.exists());
    assert!(tmp2.path().join("kept").exists());
}
