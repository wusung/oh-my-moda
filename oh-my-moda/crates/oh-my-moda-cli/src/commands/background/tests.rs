//! Unit tests for `BackgroundSessionStore` backing the top-level background
//! session commands (REQ-062 / REQ-104). Every test uses its own temp dir;
//! the real `~/.moda/background-sessions` is never touched.

use super::store::BackgroundSessionRecord;
use super::*;
use tempfile::TempDir;

fn temp_store() -> (TempDir, BackgroundSessionStore) {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    (dir, store)
}

/// Write a record with an explicit creation time (avoids same-second ties).
fn write_record(dir: &TempDir, id: &str, name: &str, created_unix: u64) {
    let record = BackgroundSessionRecord {
        id: id.to_string(),
        short_id: id.replace('-', "")[..8].to_string(),
        name: Some(name.to_string()),
        status: "stopped".to_string(),
        created_unix,
        cwd: None,
        agent_type: "default".to_string(),
        ..Default::default()
    };
    let raw = serde_json::to_string(&record).expect("serialize");
    std::fs::write(dir.path().join(format!("{id}.json")), raw).expect("write record");
}

#[test]
fn list_is_empty_when_dir_missing() {
    let dir = TempDir::new().expect("temp dir");
    let store = BackgroundSessionStore::new(dir.path().join("does-not-exist"));
    assert!(store.list().is_empty());
}

/// AC-104-01: a created session is listed with id, name and status.
#[test]
fn create_and_list_roundtrip() {
    let (_dir, store) = temp_store();
    let short = store
        .create(Some("s1".to_string()), Some("/tmp".to_string()), "default")
        .expect("create");
    let sessions = store.list();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].short_id, short);
    assert_eq!(sessions[0].name.as_deref(), Some("s1"));
    assert_eq!(sessions[0].status, "running");
}

/// AC-104-02／03: sessions resolve by short id, full UUID or name prefix.
#[test]
fn find_resolves_short_id_uuid_and_name() {
    let (_dir, store) = temp_store();
    let short = store.create(Some("alpha".to_string()), None, "default").expect("create");
    let rec = store.find(&short).expect("by short id");
    assert!(store.find(&rec.id).is_some());
    assert!(store.find("ALP").is_some());
    assert!(store.find("nope").is_none());
    assert!(store.find("  ").is_none());
}

/// AC-104-04／05: stop then rm; rm refuses a running session.
#[test]
fn rm_requires_stopped_session() {
    let (_dir, store) = temp_store();
    let short = store.create(Some("s".to_string()), None, "default").expect("create");
    assert!(store.remove(&short).is_err());
    store.set_status(&short, "stopped").expect("stop");
    assert_eq!(store.find(&short).expect("find").status, "stopped");
    store.remove(&short).expect("remove");
    assert!(store.find(&short).is_none());
}

/// AC-062-04: after `rm`, the short id still resolves to the conversation UUID.
#[test]
fn conversation_resolves_by_short_id_after_rm() {
    let (_dir, store) = temp_store();
    let short = store.create(None, None, "default").expect("create");
    let mut rec = store.find(&short).expect("find");
    let conversation = uuid::Uuid::new_v4();
    rec.conversation_id = Some(conversation.to_string());
    store.save(&rec).expect("save");
    assert_eq!(store.conversation_for_short_id(&short), Some(conversation));
    store.set_status(&short, "stopped").expect("stop");
    store.remove(&short).expect("remove");
    assert_eq!(store.conversation_for_short_id(&short), Some(conversation));
    assert_eq!(store.conversation_for_short_id("../etc"), None);
    assert_eq!(store.conversation_for_short_id("deadbeef"), None);
}

/// NFR-104-02: unknown sessions give an explicit error.
#[test]
fn unknown_session_errors_name_the_ref() {
    let (_dir, store) = temp_store();
    let err = store.set_status("missing", "stopped").expect_err("missing");
    assert!(err.contains("\"missing\" not found"), "{err}");
    let err = store.remove("missing").expect_err("missing");
    assert!(err.contains("\"missing\" not found"), "{err}");
}

/// AC-104-06: `respawn` without id targets the newest session (list is newest first).
#[test]
fn list_orders_newest_first() {
    let dir = TempDir::new().expect("temp dir");
    write_record(&dir, "11111111-1111-4111-8111-111111111111", "old", 100);
    write_record(&dir, "22222222-2222-4222-8222-222222222222", "new", 200);
    let store = BackgroundSessionStore::new(dir.path().to_path_buf());
    let names: Vec<_> = store.list().into_iter().filter_map(|s| s.name).collect();
    assert_eq!(names, ["new", "old"]);
}

/// AC-104-01: a "running" record whose process is gone reports "exited" and may be removed.
#[test]
fn dead_process_is_exited_and_removable() {
    let (_dir, store) = temp_store();
    let short = store.create(Some("gone".to_string()), None, "default").expect("create");
    let mut rec = store.find(&short).expect("find");
    rec.pid = Some(i32::MAX);
    store.save(&rec).expect("save");
    assert_eq!(store.find(&short).expect("find").live_status(), "exited");
    store.remove(&short).expect("remove exited session");
}

/// AC-104-03: `logs` prints only the most recent lines.
#[test]
fn recent_lines_keeps_tail() {
    assert_eq!(logs::recent_lines(b"a\nb\nc\n", 2), b"b\nc\n");
    assert_eq!(logs::recent_lines(b"a\nb", 5), b"a\nb");
}
