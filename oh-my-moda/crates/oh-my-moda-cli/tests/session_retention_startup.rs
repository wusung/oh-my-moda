//! REQ-176 整合測試：真實啟動路徑的保留期 sweep（AC-176-01／02／05／06／10／11／13）。
//!
//! 重現 QA 驗收腳本（tests/acceptance/SA-176.sh）的情境：`ommd --settings <檔> session list`
//! 這類短命子命令結束時，背景 sweep 必須已完成；session id 不限 UUID 形式。
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BIN: &str = env!("CARGO_BIN_EXE_ommd");
const DAY: u64 = 86_400;

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

struct Sandbox {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    home: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        let home = root.join("home");
        std::fs::create_dir_all(home.join(".moda/sessions")).unwrap();
        std::fs::create_dir_all(home.join(".moda/plans")).unwrap();
        Sandbox { _tmp: tmp, root, home }
    }

    fn sessions(&self) -> PathBuf {
        self.home.join(".moda/sessions")
    }

    fn plans(&self) -> PathBuf {
        self.home.join(".moda/plans")
    }

    /// QA 腳本的 mkrec：record 的 mtime 為現在，last_used_unix 由參數決定。
    fn record(&self, id: &str, ts: u64) {
        let body = format!(
            r#"{{"id":"{id}","created_unix":{ts},"last_used_unix":{ts},"runs":1,"pr":null,"name":null,"cwd":"/","task":null}}"#
        );
        std::fs::write(self.sessions().join(format!("{id}.json")), body).unwrap();
        std::fs::write(self.sessions().join(format!("{id}.messages.jsonl")), "t\n").unwrap();
    }

    /// 以 `--settings` 跑 `ommd [extra..] session list`（與 QA 腳本同一路徑）。
    fn run(&self, settings: &str, extra: &[&str]) -> (i32, String) {
        let path = self.root.join("settings.json");
        std::fs::write(&path, settings).unwrap();
        let mut args: Vec<&str> = vec!["--settings", path.to_str().unwrap()];
        args.extend_from_slice(extra);
        args.extend_from_slice(&["session", "list"]);
        let out = Command::new(BIN)
            .current_dir(&self.root)
            .env("HOME", &self.home)
            .env("OMMD_TMPDIR", self.root.join("tmp")) // sweep 不得碰到真實的 /tmp/ommd-<uid>
            .env_remove("OMMD_SESSIONS_DIR")
            .env_remove("OMMD_SETTINGS_FILE")
            .env_remove("OMMD_MANAGED_SETTINGS_FILE")
            .env("OMMD_BASE_URL", "http://127.0.0.1:9")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env_remove("OMMD_API_KEY")
            .env_remove("MODA_API_KEY")
            .args(&args)
            .stdin(Stdio::null())
            .output()
            .expect("spawn ommd");
        (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

fn set_old_mtime(path: &Path, days: u64) {
    let t = SystemTime::now() - Duration::from_secs(days * DAY);
    std::fs::File::options().write(true).open(path).unwrap().set_modified(t).unwrap();
}

fn exists(dir: &Path, name: &str) -> bool {
    dir.join(name).exists()
}

#[test]
fn expired_record_and_transcript_deleted_recent_kept() {
    // AC-176-01／02（QA id 形式：非 UUID）
    let sb = Sandbox::new();
    sb.record("exp-0001", now() - 40 * DAY);
    sb.record("keep-0002", now() - 12 * 3600);
    let (code, stderr) = sb.run(r#"{"cleanupPeriodDays": 1}"#, &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    let s = sb.sessions();
    assert!(!exists(&s, "exp-0001.json") && !exists(&s, "exp-0001.messages.jsonl"));
    assert!(exists(&s, "keep-0002.json") && exists(&s, "keep-0002.messages.jsonl"));
}

#[test]
fn orphan_transcript_deleted_broken_records_kept() {
    // AC-176-05／06
    let sb = Sandbox::new();
    let s = sb.sessions();
    std::fs::write(s.join("orph-0005.messages.jsonl"), "o\n").unwrap();
    set_old_mtime(&s.join("orph-0005.messages.jsonl"), 40);
    std::fs::write(s.join("brk-new.json"), "{broken json\n").unwrap();
    std::fs::write(s.join("brk-old.json"), "not json at all\n").unwrap();
    set_old_mtime(&s.join("brk-old.json"), 40);
    let (code, stderr) = sb.run(r#"{"cleanupPeriodDays": 1}"#, &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!exists(&s, "orph-0005.messages.jsonl"));
    assert!(exists(&s, "brk-new.json") && exists(&s, "brk-old.json"));
}

#[test]
fn default_thirty_days_when_key_unset() {
    // AC-176-10
    let sb = Sandbox::new();
    sb.record("old-0010", now() - 35 * DAY);
    sb.record("keep-0010", now() - 29 * DAY);
    let (code, stderr) = sb.run("{}", &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!exists(&sb.sessions(), "old-0010.json"));
    assert!(exists(&sb.sessions(), "keep-0010.json"));
}

#[test]
fn no_session_persistence_still_sweeps() {
    // AC-176-11
    let sb = Sandbox::new();
    sb.record("pers-0011", now() - 40 * DAY);
    let (code, stderr) = sb.run(r#"{"cleanupPeriodDays": 1}"#, &["--no-session-persistence"]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!exists(&sb.sessions(), "pers-0011.json"));
}

#[test]
fn expired_plan_deleted_newer_kept() {
    // AC-176-13
    let sb = Sandbox::new();
    let p = sb.plans();
    std::fs::write(p.join("sess-0013-1.md"), "old\n").unwrap();
    set_old_mtime(&p.join("sess-0013-1.md"), 40);
    std::fs::write(p.join("sess-0013-2.md"), "new\n").unwrap();
    let (code, stderr) = sb.run(r#"{"cleanupPeriodDays": 1}"#, &[]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!exists(&p, "sess-0013-1.md"));
    assert!(exists(&p, "sess-0013-2.md"));
}
