//! REQ-197 FR-197-04：scratchpad 保留期清理（AC-197-06）。
use super::super::{sweep as sweep_all, SweepStats};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAY: u64 = 86_400;

fn ago(days: u64) -> SystemTime {
    SystemTime::now() - Duration::from_secs(days * DAY)
}

fn set_mtime(path: &Path, days: u64) {
    File::open(path).unwrap().set_modified(ago(days)).unwrap();
}

struct Env {
    tmp: tempfile::TempDir,
}

impl Env {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        for d in ["sessions", "tree"] {
            fs::create_dir(tmp.path().join(d)).unwrap();
        }
        Self { tmp }
    }
    fn path(&self, p: &str) -> PathBuf {
        self.tmp.path().join(p)
    }
    /// 建立 `<tree>/<project>/<id>/scratchpad/k.txt`，整棵的 mtime 設為 `days` 天前。
    fn pad(&self, project: &str, id: &str, days: u64) -> PathBuf {
        let dir = self.path("tree").join(project).join(id);
        fs::create_dir_all(dir.join("scratchpad")).unwrap();
        fs::write(dir.join("scratchpad/k.txt"), "x").unwrap();
        for p in ["scratchpad/k.txt", "scratchpad", ""] {
            set_mtime(&dir.join(p), days);
        }
        dir
    }
    fn session(&self, id: &str, days: u64) {
        let t = ago(days).duration_since(UNIX_EPOCH).unwrap().as_secs();
        let record = serde_json::json!({"id": id, "created_unix": t, "last_used_unix": t});
        fs::write(self.path("sessions").join(format!("{id}.json")), record.to_string()).unwrap();
        fs::write(self.path("sessions").join(format!("{id}.messages.jsonl")), "{}\n").unwrap();
    }
    fn sweep(&self) -> SweepStats {
        sweep_all(&self.path("sessions"), None, Some(&self.path("tree")), 3, SystemTime::now())
    }
}

#[test]
fn removed_with_its_session_only() {
    let e = Env::new();
    e.session("a", 5);
    e.session("b", 1);
    // 即使剛修改過，也隨 session 刪除；同一 session 在另一專案的目錄也一併刪除。
    let (a, a2) = (e.pad("p", "a", 0), e.pad("q", "a", 0));
    let b = e.pad("p", "b", 9);
    let s = e.sweep();
    assert!(!a.exists() && !a2.exists());
    assert!(b.join("scratchpad/k.txt").exists(), "紀錄還在的 session 不刪，不論 mtime");
    assert_eq!((s.deleted, s.errors), (4, 0));
}

#[test]
fn without_session_data_removed_only_when_stale() {
    let e = Env::new();
    let (old, fresh) = (e.pad("p", "old", 5), e.pad("p", "fresh", 1));
    let active = e.pad("p", "active", 5);
    fs::write(active.join("scratchpad/k.txt"), "rewritten").unwrap();
    e.sweep();
    assert!(!old.exists());
    assert!(fresh.exists());
    assert!(active.exists(), "目錄本身很舊，但其中檔案剛改寫過");
}

#[test]
fn unreadable_record_or_lone_transcript_keeps_scratchpad() {
    let e = Env::new();
    fs::write(e.path("sessions/broken.json"), "not json").unwrap();
    fs::write(e.path("sessions/lone.messages.jsonl"), "{}\n").unwrap();
    let (broken, lone) = (e.pad("p", "broken", 9), e.pad("p", "lone", 9));
    e.sweep();
    assert!(broken.exists() && lone.exists());
}

#[test]
fn unrelated_directories_kept() {
    let e = Env::new();
    let other = e.path("tree/p/notes");
    fs::create_dir_all(&other).unwrap();
    set_mtime(&other, 9);
    e.sweep();
    assert!(other.exists(), "沒有 scratchpad 子目錄");
}

#[cfg(unix)]
#[test]
fn symlinks_are_not_followed() {
    use std::os::unix::fs::symlink;
    let e = Env::new();
    let victim = e.path("victim");
    fs::create_dir_all(victim.join("id/scratchpad")).unwrap();
    fs::write(victim.join("id/scratchpad/keep"), "x").unwrap();
    for p in ["id/scratchpad/keep", "id/scratchpad", "id", ""] {
        set_mtime(&victim.join(p), 9);
    }
    // 專案層、session 層是連結；過期 scratchpad 內也有連結。
    symlink(&victim, e.path("tree/link")).unwrap();
    let old = e.pad("p", "old", 9);
    symlink(victim.join("id"), e.path("tree/p/linked")).unwrap();
    e.session("gone", 9);
    let gone = e.pad("p", "gone", 0);
    symlink(&victim, gone.join("scratchpad/out")).unwrap();
    e.sweep();
    assert!(!old.exists() && !gone.exists());
    assert!(victim.join("id/scratchpad/keep").exists());

    // 樹本身是連結。
    let link = e.path("tree-link");
    symlink(&victim, &link).unwrap();
    sweep_all(&e.path("sessions"), None, Some(&link), 3, SystemTime::now());
    assert!(victim.join("id/scratchpad/keep").exists());
}
