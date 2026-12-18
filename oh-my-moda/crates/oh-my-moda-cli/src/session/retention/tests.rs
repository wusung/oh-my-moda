//! REQ-176 sweep 單元測試（AC-176-01／02／05／06／07／08／10／11／12／13）。
use super::*;
use crate::session::SessionStore;
use std::time::Duration;

const DAY: u64 = 86_400;

fn now() -> SystemTime {
    SystemTime::now()
}

fn ago(days: u64) -> SystemTime {
    now() - Duration::from_secs(days * DAY)
}

fn set_mtime(path: &Path, t: SystemTime) {
    let f = fs::OpenOptions::new().write(true).open(path).unwrap();
    f.set_modified(t).unwrap();
}

fn write_record(dir: &Path, id: &str, last_used: Option<SystemTime>, created: SystemTime) {
    let mut v = serde_json::json!({
        "id": id, "created_unix": unix_secs(created), "runs": 1
    });
    if let Some(t) = last_used {
        v["last_used_unix"] = serde_json::json!(unix_secs(t));
    }
    fs::write(dir.join(format!("{id}.json")), v.to_string()).unwrap();
}

fn write_messages(dir: &Path, id: &str) -> PathBuf {
    let p = dir.join(format!("{id}.messages.jsonl"));
    fs::write(&p, "{\"role\":\"user\",\"content\":\"hi\"}\n").unwrap();
    p
}

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

#[test]
fn expired_session_both_files_deleted_recent_kept() {
    // AC-176-01／02（cleanupPeriodDays: 1）
    let d = tempfile::tempdir().unwrap();
    let (old, fresh) = (new_id(), new_id());
    write_record(d.path(), &old, Some(ago(40)), ago(50));
    write_messages(d.path(), &old);
    write_record(d.path(), &fresh, Some(now() - Duration::from_secs(12 * 3600)), ago(50));
    write_messages(d.path(), &fresh);
    let s = sweep(d.path(), None, 1, now());
    assert!(!d.path().join(format!("{old}.json")).exists());
    assert!(!d.path().join(format!("{old}.messages.jsonl")).exists());
    assert!(d.path().join(format!("{fresh}.json")).exists());
    assert!(d.path().join(format!("{fresh}.messages.jsonl")).exists());
    assert_eq!(s.deleted, 2);
    assert_eq!(s.errors, 0);
}

#[test]
fn orphan_messages_deleted_by_mtime() {
    // AC-176-05
    let d = tempfile::tempdir().unwrap();
    let (old, fresh) = (new_id(), new_id());
    let p_old = write_messages(d.path(), &old);
    set_mtime(&p_old, ago(40));
    let p_fresh = write_messages(d.path(), &fresh);
    sweep(d.path(), None, 1, now());
    assert!(!p_old.exists());
    assert!(p_fresh.exists());
}

#[test]
fn corrupt_record_never_deleted() {
    // AC-176-06：新舊 mtime 皆不刪
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (new_id(), new_id());
    let pa = d.path().join(format!("{a}.json"));
    let pb = d.path().join(format!("{b}.json"));
    fs::write(&pa, "not json").unwrap();
    fs::write(&pb, "{\"id\":\"x\"}").unwrap(); // 可解析但兩個時間欄皆缺
    set_mtime(&pa, ago(400));
    set_mtime(&pb, ago(400));
    let s = sweep(d.path(), None, 1, now());
    assert!(pa.exists() && pb.exists());
    assert_eq!(s.skipped, 2);
    assert_eq!(s.deleted, 0);
}

#[test]
fn created_unix_fallback_when_last_used_missing() {
    // OQ-5
    let d = tempfile::tempdir().unwrap();
    let (old, fresh) = (new_id(), new_id());
    write_record(d.path(), &old, None, ago(40));
    write_record(d.path(), &fresh, None, ago(0));
    sweep(d.path(), None, 30, now());
    assert!(!d.path().join(format!("{old}.json")).exists());
    assert!(d.path().join(format!("{fresh}.json")).exists());
}

#[test]
fn missing_directories_are_noop() {
    // AC-176-07
    let d = tempfile::tempdir().unwrap();
    let s = sweep(&d.path().join("nope"), Some(&d.path().join("plans-nope")), 30, now());
    assert_eq!(s, SweepStats::default());
}

#[test]
fn default_30_days_boundary() {
    // AC-176-10
    let d = tempfile::tempdir().unwrap();
    let (a, b) = (new_id(), new_id());
    write_record(d.path(), &a, Some(ago(35)), ago(40));
    write_record(d.path(), &b, Some(ago(29)), ago(40));
    sweep(d.path(), None, oh_my_moda_config::retention::DEFAULT_CLEANUP_PERIOD_DAYS, now());
    assert!(!d.path().join(format!("{a}.json")).exists());
    assert!(d.path().join(format!("{b}.json")).exists());
}

#[test]
fn concurrent_sweeps_are_idempotent() {
    // AC-176-08
    let d = tempfile::tempdir().unwrap();
    for _ in 0..50 {
        let id = new_id();
        write_record(d.path(), &id, Some(ago(40)), ago(40));
        write_messages(d.path(), &id);
    }
    let dir = d.path().to_path_buf();
    let handles: Vec<_> = (0..2)
        .map(|_| {
            let dir = dir.clone();
            std::thread::spawn(move || sweep(&dir, None, 1, now()))
        })
        .collect();
    let stats: Vec<SweepStats> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(stats.iter().map(|s| s.errors).sum::<u64>(), 0);
    assert_eq!(stats.iter().map(|s| s.deleted).sum::<u64>(), 100);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
}

#[test]
fn swept_sessions_disappear_from_list() {
    // AC-176-12：sweep 後 list_sessions（/resume picker 來源）不再列出
    let d = tempfile::tempdir().unwrap();
    let (old, fresh) = (new_id(), new_id());
    write_record(d.path(), &old, Some(ago(40)), ago(40));
    write_record(d.path(), &fresh, Some(ago(0)), ago(0));
    sweep(d.path(), None, 1, now());
    let ids: Vec<String> = SessionStore::new(d.path().to_path_buf())
        .list_sessions()
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert!(!ids.contains(&old));
    assert!(ids.contains(&fresh));
}

#[test]
fn unrelated_files_untouched() {
    let d = tempfile::tempdir().unwrap();
    for name in ["notes.json", "x.messages.jsonl", "abc.json.tmp-1-2", "README.md"] {
        let p = d.path().join(name);
        fs::write(&p, "x").unwrap();
        set_mtime(&p, ago(400));
    }
    let s = sweep(d.path(), Some(d.path()), 1, now());
    assert_eq!(s.candidates, 0);
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 4);
}

#[test]
fn plan_files_swept_by_mtime() {
    // AC-176-13
    let d = tempfile::tempdir().unwrap();
    let sessions = d.path().join("sessions");
    let plans = d.path().join("plans");
    fs::create_dir_all(&plans).unwrap();
    let old = plans.join(format!("{}-1.md", new_id()));
    let fresh = plans.join(format!("{}-2.md", new_id()));
    let other = plans.join("my-notes-3.md");
    for p in [&old, &fresh, &other] {
        fs::write(p, "# plan").unwrap();
    }
    set_mtime(&old, ago(40));
    set_mtime(&other, ago(40));
    sweep(&sessions, Some(&plans), 1, now());
    assert!(!old.exists());
    assert!(fresh.exists());
    assert!(other.exists());
}

#[cfg(unix)]
#[test]
fn readonly_plans_dir_does_not_fail() {
    // AC-176-13：唯讀 plansDirectory 不影響（不 panic、只計 errors）
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    let plans = d.path().join("plans");
    fs::create_dir_all(&plans).unwrap();
    let old = plans.join(format!("{}-1.md", new_id()));
    fs::write(&old, "# plan").unwrap();
    set_mtime(&old, ago(40));
    fs::set_permissions(&plans, fs::Permissions::from_mode(0o500)).unwrap();
    let s = sweep(&d.path().join("sessions"), Some(&plans), 1, now());
    fs::set_permissions(&plans, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(s.candidates, 1);
    assert!(s.deleted + s.errors == 1); // root 可刪；一般使用者計 errors
}

#[test]
fn plan_file_name_pattern() {
    let id = new_id();
    assert!(is_plan_file(&format!("{id}-1.md")));
    assert!(is_plan_file(&format!("{id}-42.md")));
    assert!(!is_plan_file(&format!("{id}-.md")));
    assert!(!is_plan_file(&format!("{id}-x.md")));
    assert!(!is_plan_file("test-session-001-1.md"));
    assert!(!is_plan_file(&format!("{id}-1.txt")));
}

#[test]
fn debug_line_has_all_counts() {
    // AC-176-09：一行統計
    let s = SweepStats { candidates: 3, deleted: 2, skipped: 1, errors: 0 };
    let line = s.debug_line();
    assert!(!line.contains('\n'));
    for k in ["candidates=3", "deleted=2", "skipped=1", "errors=0"] {
        assert!(line.contains(k), "{line}");
    }
}

#[test]
fn plans_dir_expands_home_and_default() {
    let home = dirs::home_dir().unwrap();
    assert_eq!(plans_dir(""), Some(home.join(".moda/plans")));
    assert_eq!(plans_dir("~/p"), Some(home.join("p")));
    assert_eq!(plans_dir("/tmp/p"), Some(PathBuf::from("/tmp/p")));
}
